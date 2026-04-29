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
    Room.clear
  end

  describe 'GET /' do
    it 'returns service info' do
      get '/'
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body['service']).to eq('ruby-websocket')
      expect(body['status']).to eq('ok')
    end
  end

  describe 'POST /rooms' do
    it 'creates a room' do
      post '/rooms', { name: 'general' }.to_json, 'CONTENT_TYPE' => 'application/json'
      expect(last_response.status).to eq(201)
      body = JSON.parse(last_response.body)
      expect(body['room']['name']).to eq('general')
    end

    it 'returns 400 when name is missing' do
      post '/rooms', { description: 'test' }.to_json, 'CONTENT_TYPE' => 'application/json'
      expect(last_response.status).to eq(400)
      body = JSON.parse(last_response.body)
      expect(body['error']).to be
    end
  end

  describe 'GET /rooms' do
    it 'returns empty list initially' do
      get '/rooms'
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body['count']).to eq(0)
    end

    it 'returns created rooms' do
      post '/rooms', { name: 'general' }.to_json, 'CONTENT_TYPE' => 'application/json'
      get '/rooms'
      body = JSON.parse(last_response.body)
      expect(body['count']).to eq(1)
      expect(body['rooms'][0]['name']).to eq('general')
    end
  end

  describe 'DELETE /rooms/:name' do
    it 'deletes an existing room' do
      post '/rooms', { name: 'general' }.to_json, 'CONTENT_TYPE' => 'application/json'
      delete '/rooms/general'
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body['message']).to eq('room deleted')
    end

    it 'returns 404 for non-existent room' do
      delete '/rooms/nonexistent'
      expect(last_response.status).to eq(404)
      body = JSON.parse(last_response.body)
      expect(body['error']).to be
    end
  end
end
