use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

const DELAY: Duration = Duration::from_secs(2);

type Job = Box<dyn FnOnce(&Path) -> io::Result<()> + Send>;

enum Request {
    Save(PathBuf, Job),
    Flush(Sender<io::Result<()>>),
}

struct Channel {
    requests: Sender<Request>,
}

#[derive(Clone)]
pub struct Writer {
    channel: Arc<Channel>,
}

#[derive(Default)]
struct Worker {
    pending: BTreeMap<PathBuf, Job>,
    due: Option<Instant>,
}

fn report(path: &Path, written: io::Result<()>) -> io::Result<()> {
    if let Err(error) = &written {
        eprintln!("magpie: could not save {}: {error}", path.display());
    }
    written
}

impl Worker {
    fn next(&self, requests: &Receiver<Request>) -> Result<Request, RecvTimeoutError> {
        match self.due {
            Some(due) => requests.recv_timeout(due.saturating_duration_since(Instant::now())),
            None => requests.recv().map_err(|_| RecvTimeoutError::Disconnected),
        }
    }

    fn queue(&mut self, path: PathBuf, job: Job) {
        self.pending.insert(path, job);
        self.due.get_or_insert_with(|| Instant::now() + DELAY);
    }

    fn write_pending(&mut self) -> io::Result<()> {
        self.due = None;
        std::mem::take(&mut self.pending)
            .into_iter()
            .map(|(path, job)| report(&path, job(&path)))
            .fold(Ok(()), Result::and)
    }

    fn run(mut self, requests: Receiver<Request>) {
        loop {
            match self.next(&requests) {
                Ok(Request::Save(path, job)) => self.queue(path, job),
                Ok(Request::Flush(done)) => {
                    done.send(self.write_pending()).ok();
                }
                Err(RecvTimeoutError::Timeout) => {
                    self.write_pending().ok();
                }
                Err(RecvTimeoutError::Disconnected) => {
                    self.write_pending().ok();
                    return;
                }
            }
        }
    }
}

impl Channel {
    fn flush(&self) -> io::Result<()> {
        let (done, finished) = mpsc::channel();
        self.requests
            .send(Request::Flush(done))
            .map_err(|_| io::Error::other("the writer stopped"))?;
        finished
            .recv()
            .map_err(|_| io::Error::other("the writer stopped"))?
    }
}

impl Drop for Channel {
    fn drop(&mut self) {
        self.flush().ok();
    }
}

impl Writer {
    pub fn spawn() -> io::Result<Self> {
        let (requests, received) = mpsc::channel();
        thread::Builder::new()
            .name("magpie-writer".to_owned())
            .spawn(move || Worker::default().run(received))?;
        Ok(Self {
            channel: Arc::new(Channel { requests }),
        })
    }

    pub fn save(
        &self,
        path: PathBuf,
        write: impl FnOnce(&Path) -> io::Result<()> + Send + 'static,
    ) {
        self.channel
            .requests
            .send(Request::Save(path, Box::new(write)))
            .ok();
    }

    pub fn flush(&self) -> io::Result<()> {
        self.channel.flush()
    }
}
