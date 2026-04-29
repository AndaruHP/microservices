require "sinatra"
require "json"
require "uuid"
require_relative "event_service"
require_relative "sse_handler"
require_relative "models"

set :port, 8085
set :bind, "0.0.0.0"
set :environment, ENV["RACK_ENV"] || "development"
set :logging, true

configure do
  EventService.start
end

before do
  logger.info "#{request.request_method} #{request.path_info}"
end

get "/" do
  content_type :json
  {
    service: "ruby-sse",
    version: "1.0.0",
    endpoints: {
      stream: "GET /stream/events",
      stream_by_type: "GET /stream/events/:type",
      events: "GET /events",
      count: "GET /events/count",
    },
  }.to_json
end

get "/stream/events" do
  event_type = params[:type]
  handler = SSEHandler.new(event_type)
  handler.stream
end

get "/stream/events/:type" do
  event_type = params[:type]
  handler = SSEHandler.new(event_type)
  handler.stream
end

get "/events" do
  content_type :json
  limit = (params[:limit] || 50).to_i
  events = EventService.recent_events(limit)
  events.to_json
end

get "/events/count" do
  content_type :json
  { count: EventService.event_count }.to_json
end

post "/events/publish" do
  data = JSON.parse(request.body.read)
  event = EventService.publish(
    type: data["type"] || "custom",
    payload: data["payload"] || {},
  )
  status 201
  event.to_json
end

at_exit do
  EventService.stop
end
