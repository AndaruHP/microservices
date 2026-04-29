require 'sinatra/base'
require 'json'
require 'logger'
require 'faye/websocket'
require 'eventmachine'
require 'uri'
require_relative 'websocket_handler'
require_relative 'room'
require_relative 'models'

class App < Sinatra::Base
  configure do
    set :port, 8082
    set :bind, '0.0.0.0'
    set :environment, ENV.fetch('RACK_ENV', 'development')
    set :logging, true
  end

  before do
    content_type :json
    @logger = Logger.new($stdout)
    @logger.progname = 'ruby-websocket'
  end

  get '/' do
    status 200
    { status: 'ok', service: 'ruby-websocket', version: '1.0.0' }.to_json
  end

  get '/health' do
    status 200
    { status: 'healthy', rooms: Room.all.size, connections: WebSocketHandler.connection_count }.to_json
  end

  post '/rooms' do
    body = JSON.parse(request.body.read)
    name = body['name']

    unless name && !name.strip.empty?
      status 400
      return { error: 'missing required field: name' }.to_json
    end

    room = Room.create(name: name.strip)
    @logger.info "Room created: #{room.name}"
    status 201
    { message: 'room created', room: room.to_h }.to_json
  end

  get '/rooms' do
    rooms = Room.all
    status 200
    { rooms: rooms.map(&:to_h), count: rooms.size }.to_json
  end

  delete '/rooms/:name' do
    name = params['name']
    room = Room.find(name)

    unless room
      status 404
      return { error: 'room not found' }.to_json
    end

    Room.delete(name)
    @logger.info "Room deleted: #{name}"
    status 200
    { message: 'room deleted', room: room.to_h }.to_json
  end

  get '/ws' do
    if Faye::WebSocket.websocket?(env)
      ws = Faye::WebSocket.new(env)

      WebSocketHandler.handle(ws, @logger)

      body = [200, {}, []]
    else
      status 400
      { error: 'WebSocket upgrade required' }.to_json
    end
  end

  run! if app_file == $0
end
