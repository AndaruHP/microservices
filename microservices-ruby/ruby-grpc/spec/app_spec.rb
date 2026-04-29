require 'simplecov'
SimpleCov.start

require 'rspec'
require 'rack/test'
require 'json'
require_relative '../app'

RSpec.describe App do
  include Rack::Test::Methods

  def app
    App
  end

  before do
    OrderModel.clear
  end

  describe 'GET /' do
    it 'returns service info' do
      get '/'
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body['service']).to eq('ruby-grpc')
      expect(body['status']).to eq('ok')
      expect(body['grpc_port']).to eq(9090)
    end
  end

  describe 'POST /api/orders' do
    it 'creates an order' do
      post '/api/orders', { customer: 'alice', item: 'laptop', quantity: 1 }.to_json, 'CONTENT_TYPE' => 'application/json'
      expect(last_response.status).to eq(201)
      body = JSON.parse(last_response.body)
      expect(body['order']['customer']).to eq('alice')
      expect(body['order']['item']).to eq('laptop')
      expect(body['order']['status']).to eq('created')
    end

    it 'returns 400 when fields are missing' do
      post '/api/orders', { customer: 'charlie' }.to_json, 'CONTENT_TYPE' => 'application/json'
      expect(last_response.status).to eq(400)
      body = JSON.parse(last_response.body)
      expect(body['error']).to be
    end
  end

  describe 'GET /api/orders/:customer' do
    it 'returns empty list for unknown customer' do
      get '/api/orders/alice'
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body['count']).to eq(0)
    end

    it 'returns orders for customer' do
      post '/api/orders', { customer: 'alice', item: 'laptop', quantity: 1 }.to_json, 'CONTENT_TYPE' => 'application/json'
      get '/api/orders/alice'
      body = JSON.parse(last_response.body)
      expect(body['count']).to eq(1)
      expect(body['orders'][0]['item']).to eq('laptop')
    end
  end
end
