require "opentelemetry-sdk"
require "opentelemetry-exporter-jaeger"

class Tracing
  def self.init
    OpenTelemetry::SDK.configure do |c|
      c.service_name = "ruby-tracing"
      c.use "OpenTelemetry::Instrumentation::Sinatra"
      c.add_span_processor(
        OpenTelemetry::SDK::Trace::Export::SimpleSpanProcessor.new(
          OpenTelemetry::Exporter::Jaeger::Exporter.new(
            endpoint: ENV["JAEGER_ENDPOINT"] || "http://localhost:14268/api/traces"
          )
        )
      )
    end
  end

  def self.tracer
    OpenTelemetry.tracer_provider.tracer("ruby-tracing", "1.0.0")
  end

  def self.in_span(name, attributes = {})
    tracer.in_span(name, kind: :server, attributes: attributes) do |span|
      yield span if block_given?
    end
  end

  def self.log_request(method, path)
    tracer.in_span("HTTP #{method} #{path}", kind: :server) do |span|
      span.set_attribute("http.method", method)
      span.set_attribute("http.path", path)
    end
  end

  def self.record_error(error)
    tracer.in_span("error") do |span|
      span.record_exception(error)
      span.set_status(OpenTelemetry::Trace::Status.error, error.message)
    end
  end

  def self.inject_context!(headers)
    carrier = {}
    OpenTelemetry.propagation.inject(carrier)
    headers.merge!(carrier)
  end

  def self.extract_context(headers)
    OpenTelemetry.propagation.extract(headers)
  end
end
