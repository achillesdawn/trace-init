use tracing_subscriber::{filter::Targets, layer::SubscriberExt, util::SubscriberInitExt};

pub fn init_local_tracing(target: &str) {
    let target = Targets::new().with_target(target.replace("-", "_"), tracing::Level::TRACE);

    let timer = tracing_subscriber::fmt::time::ChronoLocal::new("%H:%M:%S%.3f".to_owned());

    let layer = tracing_subscriber::fmt::layer()
        .compact()
        .with_timer(timer)
        .with_target(false);

    if tracing_subscriber::registry()
        .with(layer)
        .with(target)
        .try_init()
        .is_err()
    {
        eprintln!("tracing already init");
    }
}
