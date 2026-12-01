use std::{
    collections::HashMap,
    fmt,
    sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError},
    time::{Duration, Instant},
};

use super::{
    api,
    cache::{Cache, Key},
    category::Categories,
    segment::Segment,
    video::VideoId,
};

#[derive(Clone, Debug)]
pub enum Error {
    Network(Arc<ureq::Error>),
    Response(Arc<serde_json::Error>),
}

type Fetch = Result<Vec<Segment>, Error>;
type Flight = Arc<OnceLock<Fetch>>;

pub struct Client {
    agent: ureq::Agent,
    cache: Mutex<Cache>,
    flights: Mutex<HashMap<Key, Flight>>,
}

const TIMEOUT: Duration = Duration::from_secs(3);
const CACHE_ENTRIES: usize = 256;
const CACHE_LIFETIME: Duration = Duration::from_secs(15 * 60);
const MAX_RESPONSE_BYTES: u64 = 1024 * 1024;
const NOT_FOUND: u16 = 404;

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Network(error) => write!(formatter, "SponsorBlock request failed: {error}"),
            Self::Response(error) => write!(formatter, "SponsorBlock reply unreadable: {error}"),
        }
    }
}

impl std::error::Error for Error {}

impl Default for Client {
    fn default() -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .build()
            .into();
        Self {
            agent,
            cache: Mutex::new(Cache::new(CACHE_ENTRIES, CACHE_LIFETIME)),
            flights: Mutex::default(),
        }
    }
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn network(error: ureq::Error) -> Error {
    Error::Network(Arc::new(error))
}

impl Client {
    fn body(&self, address: &str) -> Result<Option<String>, Error> {
        let response = match self.agent.get(address).call() {
            Ok(response) => response,
            Err(ureq::Error::StatusCode(NOT_FOUND)) => return Ok(None),
            Err(error) => return Err(network(error)),
        };
        response
            .into_body()
            .with_config()
            .limit(MAX_RESPONSE_BYTES)
            .read_to_string()
            .map(Some)
            .map_err(network)
    }

    fn fetch(&self, video: &VideoId, categories: Categories) -> Fetch {
        let Some(body) = self.body(&api::address(video, categories))? else {
            return Ok(Vec::new());
        };
        api::parse(&body, video).map_err(|error| Error::Response(Arc::new(error)))
    }

    fn download(&self, key: &Key) -> Fetch {
        let (video, categories) = key;
        let segments = self.fetch(video, *categories)?;
        locked(&self.cache).insert(key.clone(), segments.clone(), Instant::now());
        Ok(segments)
    }

    fn settle(&self, key: &Key) -> Fetch {
        let cached = locked(&self.cache).get(key, Instant::now());
        let fetched = cached.map_or_else(|| self.download(key), Ok);
        locked(&self.flights).remove(key);
        fetched
    }

    fn flight(&self, key: &Key) -> Flight {
        Arc::clone(locked(&self.flights).entry(key.clone()).or_default())
    }

    pub fn segments(&self, video: &VideoId, categories: Categories) -> Fetch {
        if categories.is_empty() {
            return Ok(Vec::new());
        }
        let key = (video.clone(), categories);
        self.flight(&key).get_or_init(|| self.settle(&key)).clone()
    }
}
