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
    Order.clear
  end

  describe 'GET /' do
    it 'returns service info' do
      get '/'
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body['service']).to eq('ruby-kafka')
      expect(body['status']).to eq('ok')
    end
  end

  describe 'POST /orders' do
    it 'creates an order' do
      post '/orders', { item: 'laptop' }.to_json, 'CONTENT_TYPE' => 'application/json'
      expect(last_response.status).to eq(201)
      body = JSON.parse(last_response.body)
      expect(body['order']['item']).to eq('laptop')
      expect(body['order']['status']).to eq('created')
    end

    it 'returns 400 when item is missing' do
      post '/orders', { quantity: 5 }.to_json, 'CONTENT_TYPE' => 'application/json'
      expect(last_response.status).to eq(400)
      body = JSON.parse(last_response.body)
      expect(body['error']).to be
    end
  end

  describe 'GET /orders' do
    it 'returns empty list initially' do
      get '/orders'
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body['count']).to eq(0)
    end
  end
end
