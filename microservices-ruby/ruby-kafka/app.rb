require 'sinatra/base'
require 'json'
require 'logger'
require_relative 'producer'
require_relative 'consumer'
require_relative 'models'

class App < Sinatra::Base
  configure do
    set :port, 8080
    set :bind, '0.0.0.0'
    set :environment, ENV.fetch('RACK_ENV', 'development')
    set :logging, true
  end

  before do
    content_type :json
    @logger = Logger.new($stdout)
    @logger.progname = 'ruby-kafka'
  end

  get '/' do
    status 200
    { status: 'ok', service: 'ruby-kafka', version: '1.0.0' }.to_json
  end

  get '/health' do
    status 200
    { status: 'healthy', kafka_connected: KafkaProducer.connected? }.to_json
  end

  post '/orders' do
    body = JSON.parse(request.body.read)
    item = body['item']

    unless item && !item.strip.empty?
      status 400
      return { error: 'missing required field: item' }.to_json
    end

    order = Order.new(
      id: SecureRandom.uuid,
      item: item,
      status: 'created',
      timestamp: Time.now.iso8601
    )

    begin
      KafkaProducer.produce(order.to_h)
      @logger.info "Order produced: #{order.id} - #{order.item}"
      status 201
      { message: 'order created', order: order.to_h }.to_json
    rescue StandardError => e
      @logger.error "Failed to produce order: #{e.message}"
      status 500
      { error: 'failed to create order', details: e.message }.to_json
    end
  end

  get '/orders' do
    orders = Order.all
    status 200
    { orders: orders, count: orders.size }.to_json
  end

  run! if app_file == $0
end
