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
    Message.clear
  end

  describe 'GET /' do
    it 'returns service info' do
      get '/'
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body['service']).to eq('ruby-rabbitmq')
      expect(body['status']).to eq('ok')
    end
  end

  describe 'POST /messages' do
    it 'publishes a message' do
      post '/messages', { content: 'test order' }.to_json, 'CONTENT_TYPE' => 'application/json'
      expect(last_response.status).to eq(201)
      body = JSON.parse(last_response.body)
      expect(body['data']['content']).to eq('test order')
      expect(body['data']['status']).to eq('published')
    end

    it 'returns 400 when content is missing' do
      post '/messages', { quantity: 3 }.to_json, 'CONTENT_TYPE' => 'application/json'
      expect(last_response.status).to eq(400)
      body = JSON.parse(last_response.body)
      expect(body['error']).to be
    end
  end

  describe 'GET /messages' do
    it 'returns empty list initially' do
      get '/messages'
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body['count']).to eq(0)
    end
  end

  describe 'DELETE /messages' do
    it 'clears all messages' do
      delete '/messages'
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body['message']).to eq('messages cleared')
    end
  end
end
