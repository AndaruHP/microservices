use opentelemetry_sdk::trace::Tracer;
use opentelemetry::global;
use opentelemetry::trace::TracerProvider;
use opentelemetry_otlp::WithExportConfig;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

pub fn init_tracing(service_name: &str) -> Result<Tracer, Box<dyn std::error::Error>> {
    let exporter = opentelemetry_otlp::SpanExporter::builder()
        .with_tonic()
        .with_endpoint("http://localhost:14268/api/traces")
        .build()?;

    let provider = opentelemetry_sdk::trace::Builder::default()
        .with_batch_exporter(exporter, opentelemetry_sdk::runtime::Tokio)
        .with_resource(opentelemetry_sdk::Resource::new(vec![
            opentelemetry::KeyValue::new("service.name", service_name.to_string()),
        ]))
        .build();

    let tracer = provider.tracer(service_name.to_string());

    let opentelemetry = tracing_opentelemetry::layer().with_tracer(tracer.clone());
    let env_filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));

    tracing_subscriber::registry()
        .with(env_filter)
        .with(opentelemetry)
        .try_init()?;

    Ok(tracer)
}

pub fn shutdown_tracer(_tracer: Tracer) {
    global::shutdown_tracer_provider();
}
