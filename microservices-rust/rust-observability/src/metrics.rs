use prometheus::{Registry, Counter, Gauge, Histogram, HistogramOpts, Encoder};
use std::sync::Arc;

pub struct AppMetrics {
    pub registry: Registry,
    pub orders_created: Counter,
    pub orders_total: Gauge,
    pub order_value: Histogram,
    pub request_duration: Histogram,
    pub request_count: Counter,
}

impl AppMetrics {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let registry = Registry::new();

        let orders_created = Counter::new("orders_created_total", "Total orders created")?;
        let orders_total = Gauge::new("orders_total", "Current total number of orders")?;
        let order_value = Histogram::with_opts(HistogramOpts::new(
            "order_value_usd",
            "Order value in USD",
        ))?;
        let request_duration = Histogram::with_opts(HistogramOpts::new(
            "request_duration_seconds",
            "Request duration in seconds",
        ))?;
        let request_count = Counter::new("requests_total", "Total HTTP requests")?;

        registry.register(Box::new(orders_created.clone()))?;
        registry.register(Box::new(orders_total.clone()))?;
        registry.register(Box::new(order_value.clone()))?;
        registry.register(Box::new(request_duration.clone()))?;
        registry.register(Box::new(request_count.clone()))?;

        Ok(Self {
            registry,
            orders_created,
            orders_total,
            order_value,
            request_duration,
            request_count,
        })
    }

    pub fn record_order_created(&self) {
        self.orders_created.inc();
    }

    pub fn set_orders_total(&self, count: usize) {
        self.orders_total.set(count as f64);
    }

    pub fn record_order_value(&self, value: f64) {
        self.order_value.observe(value);
    }

    pub fn record_request_duration(&self, duration: f64) {
        self.request_duration.observe(duration);
    }

    pub fn increment_request_count(&self) {
        self.request_count.inc();
    }
}

pub type Metrics = Arc<AppMetrics>;
