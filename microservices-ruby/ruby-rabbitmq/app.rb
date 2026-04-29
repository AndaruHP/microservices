require 'sinatra/base'
require 'json'
require 'logger'
require_relative 'producer'
require_relative 'consumer'
require_relative 'dlq'
require_relative 'models'
require_relative 'config'

class App < Sinatra::Base
  configure do
    set :port, 8081
    set :bind, '0.0.0.0'
    set :environment, ENV.fetch('RACK_ENV', 'development')
    set :logging, true
  end

  before do
    content_type :json
    @logger = Logger.new($stdout)
    @logger.progname = 'ruby-rabbitmq'
  end

  get '/' do
    status 200
    { status: 'ok', service: 'ruby-rabbitmq', version: '1.0.0' }.to_json
  end

  get '/health' do
    status 200
    { status: 'healthy', rabbitmq_connected: RabbitMQProducer.connected? }.to_json
  end

  post '/messages' do
    body = JSON.parse(request.body.read)
    content = body['content']

    unless content && !content.strip.empty?
      status 400
      return { error: 'missing required field: content' }.to_json
    end

    message = Message.new(
      id: SecureRandom.uuid,
      content: content,
      status: 'published',
      timestamp: Time.now.iso8601
    )

    begin
      RabbitMQProducer.publish(message.to_h)
      @logger.info "Message published: #{message.id}"
      status 201
      { message: 'message published', data: message.to_h }.to_json
    rescue StandardError => e
      @logger.error "Failed to publish message: #{e.message}"
      status 500
      { error: 'failed to publish message', details: e.message }.to_json
    end
  end

  get '/messages' do
    messages = Message.all
    status 200
    { messages: messages, count: messages.size }.to_json
  end

  delete '/messages' do
    Message.clear
    status 200
    { message: 'messages cleared' }.to_json
  end

  run! if app_file == $0
end
