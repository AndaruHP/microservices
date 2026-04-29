const { NodeSDK } = require('@opentelemetry/sdk-node');
const { JaegerExporter } = require('@opentelemetry/exporter-jaeger');
const { TraceIdRatioBasedSampler } = require('@opentelemetry/core');
const { getNodeAutoInstrumentations } = require('@opentelemetry/auto-instrumentations-node');
const { Resource } = require('@opentelemetry/resources');
const { SEMRESATTRS_SERVICE_NAME } = require('@opentelemetry/semantic-conventions');

const sdk = new NodeSDK({
  resource: new Resource({
    [SEMRESATTRS_SERVICE_NAME]: 'nodejs-tracing-order-service'
  }),
  traceExporter: new JaegerExporter({
    endpoint: 'http://localhost:14268/api/traces'
  }),
  instrumentations: [
    getNodeAutoInstrumentations()
  ],
  sampler: new TraceIdRatioBasedSampler(1.0)
});

sdk.start();
console.log('OpenTelemetry SDK started - sending traces to Jaeger');

async function shutdownTracing() {
  await sdk.shutdown();
  console.log('OpenTelemetry SDK shut down');
}

module.exports = { shutdownTracing };
