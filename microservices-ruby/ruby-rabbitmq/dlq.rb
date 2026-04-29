require 'bunny'
require 'json'
require 'logger'
require_relative 'config'

class DeadLetterQueueConsumer
  class << self
    def consume
      logger = Logger.new($stdout)
      logger.progname = 'dlq-consumer'

      session = Bunny.new(
        hostname: RabbitMQConfig::HOST,
        port: RabbitMQConfig::PORT,
        vhost: RabbitMQConfig::VHOST,
        user: RabbitMQConfig::USER,
        pass: RabbitMQConfig::PASS
      )
      session.start

      channel = session.create_channel

      exchange = channel.topic(
        RabbitMQConfig::DLX_EXCHANGE,
        durable: true
      )

      queue = channel.queue(
        RabbitMQConfig::DLX_QUEUE,
        durable: true
      )

      queue.bind(exchange, routing_key: RabbitMQConfig::DLX_ROUTING_KEY)

      logger.info "DLQ Consumer started, listening on: #{RabbitMQConfig::DLX_QUEUE}"

      begin
        queue.subscribe(manual_ack: true) do |_metadata, _properties, body|
          begin
            data = JSON.parse(body)
            logger.warn "Dead letter received: id=#{data['id']} reason=#{data['reason']}"

            # Store or process dead letter
            DeadLetter.create(
              id: data['id'],
              original_content: data['content'],
              reason: data['reason'] || 'unknown',
              timestamp: Time.now.iso8601
            )

            _metadata.ack
          rescue JSON::ParserError => e
            logger.error "Invalid DLQ JSON: #{e.message}"
            _metadata.ack
          rescue StandardError => e
            logger.error "Error processing DLQ message: #{e.message}"
            _metadata.ack
          end
        end

        logger.info 'DLQ Consumer running. Press Ctrl+C to stop.'
        sleep
      rescue Interrupt
        logger.info 'DLQ Consumer shutting down...'
        channel.close
        session.close
      end
    end
  end
end

class DeadLetter
  attr_reader :id, :original_content, :reason, :timestamp

  @@letters = []
  @@mutex = Mutex.new

  def initialize(id:, original_content:, reason:, timestamp:)
    @id = id
    @original_content = original_content
    @reason = reason
    @timestamp = timestamp
  end

  def self.create(id:, original_content:, reason:, timestamp:)
    letter = new(id: id, original_content: original_content, reason: reason, timestamp: timestamp)
    @@mutex.synchronize { @@letters << letter }
    letter
  end

  def self.all
    @@mutex.synchronize { @@letters.dup }
  end
end
