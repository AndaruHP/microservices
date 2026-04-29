const promClient = require('prom-client');

const register = new promClient.Registry();

promClient.collectDefaultMetrics({ register, prefix: 'nodejs_' });

const httpRequestsTotal = new promClient.Counter({
  name: 'http_requests_total',
  help: 'Total number of HTTP requests',
  labelNames: ['method', 'route', 'status_code']
});

const httpRequestDuration = new promClient.Histogram({
  name: 'http_request_duration_seconds',
  help: 'Duration of HTTP requests in seconds',
  labelNames: ['method', 'route'],
  buckets: [0.01, 0.05, 0.1, 0.5, 1, 2, 5]
});

const orderCount = new promClient.Gauge({
  name: 'orders_total',
  help: 'Total number of orders'
});

const activeRequests = new promClient.Gauge({
  name: 'active_requests',
  help: 'Number of active HTTP requests'
});

register.registerMetric(httpRequestsTotal);
register.registerMetric(httpRequestDuration);
register.registerMetric(orderCount);
register.registerMetric(activeRequests);

function metricsMiddleware(req, res, next) {
  activeRequests.inc();
  const end = httpRequestDuration.startTimer();

  res.on('finish', () => {
    activeRequests.dec();
    httpRequestsTotal.inc({
      method: req.method,
      route: req.route?.path || req.path,
      status_code: res.statusCode
    });
    end({
      method: req.method,
      route: req.route?.path || req.path
    });
  });

  next();
}

async function metricsEndpoint(req, res) {
  res.set('Content-Type', register.contentType);
  res.end(await register.metrics());
}

function setOrderCount(count) {
  orderCount.set(count);
}

module.exports = {
  metricsMiddleware,
  metricsEndpoint,
  setOrderCount,
  register
};
