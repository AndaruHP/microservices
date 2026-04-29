require 'sinatra/base'
require 'json'
require 'logger'
require 'grpc'
require_relative 'grpc_server'
require_relative 'grpc_interceptor'
require_relative 'rest_gateway'
require_relative 'models'

class App < Sinatra::Base
  configure do
    set :port, 8083
    set :bind, '0.0.0.0'
    set :environment, ENV.fetch('RACK_ENV', 'development')
    set :logging, true
  end

  before do
    content_type :json
    @logger = Logger.new($stdout)
    @logger.progname = 'ruby-grpc'
  end

  get '/' do
    status 200
    {
      status: 'ok',
      service: 'ruby-grpc',
      version: '1.0.0',
      grpc_port: 9090
    }.to_json
  end

  get '/health' do
    status 200
    { status: 'healthy', grpc_running: true }.to_json
  end

  post '/api/orders' do
    body = JSON.parse(request.body.read)
    customer = body['customer']
    item = body['item']
    quantity = body.fetch('quantity', 1)

    unless customer && item
      status 400
      return { error: 'missing required fields: customer, item' }.to_json
    end

    begin
      order = OrderServiceGateway.create_order(customer, item, quantity)
      @logger.info "Order created via REST: #{order[:id]}"
      status 201
      { message: 'order created', order: order }.to_json
    rescue StandardError => e
      @logger.error "Failed to create order: #{e.message}"
      status 500
      { error: 'failed to create order', details: e.message }.to_json
    end
  end

  get '/api/orders/:customer' do
    customer = params['customer']

    begin
      orders = OrderServiceGateway.get_orders_by_customer(customer)
      status 200
      { customer: customer, orders: orders, count: orders.size }.to_json
    rescue StandardError => e
      @logger.error "Failed to get orders: #{e.message}"
      status 500
      { error: 'failed to get orders', details: e.message }.to_json
    end
  end

  run! if app_file == $0
end
