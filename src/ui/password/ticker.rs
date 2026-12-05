use std::time::Duration;

use gpui::{Context, Task};

const TICK: Duration = Duration::from_secs(1);

pub fn tick<T: 'static>(cx: &mut Context<T>) -> Task<()> {
    cx.spawn(async move |entity, cx| {
        loop {
            cx.background_executor().timer(TICK).await;
            if entity.update(cx, |_, cx| cx.notify()).is_err() {
                return;
            }
        }
    })
}
