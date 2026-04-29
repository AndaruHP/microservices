require 'bunny'
require 'json'
require 'logger'
require_relative 'config'

class RabbitMQConsumer
  class << self
    def consume
      logger = Logger.new($stdout)
      logger.progname = 'rabbitmq-consumer'

      session = Bunny.new(
        hostname: RabbitMQConfig::HOST,
        port: RabbitMQConfig::PORT,
        vhost: RabbitMQConfig::VHOST,
        user: RabbitMQConfig::USER,
        pass: RabbitMQConfig::PASS
      )
      session.start

      channel = session.create_channel
      channel.prefetch(5)

      exchange = channel.topic(
        RabbitMQConfig::EXCHANGE_NAME,
        durable: true
      )

      queue = channel.queue(
        RabbitMQConfig::QUEUE_NAME,
        durable: true,
        arguments: {
          'x-dead-letter-exchange' => RabbitMQConfig::DLX_EXCHANGE
        }
      )

      queue.bind(exchange, routing_key: RabbitMQConfig::ROUTING_KEY)

      logger.info "Consumer started, listening on queue: #{RabbitMQConfig::QUEUE_NAME}"

      begin
        queue.subscribe(manual_ack: true) do |_metadata, _properties, body|
          begin
            data = JSON.parse(body)
            logger.info "Received message: id=#{data['id']} content=#{data['content']}"

            process_message(data)
            _metadata.ack

            logger.info "Message acknowledged: #{data['id']}"
          rescue JSON::ParserError => e
            logger.error "Invalid JSON: #{e.message}"
            _metadata.reject(requeue: false)
          rescue StandardError => e
            logger.error "Error processing message: #{e.message}"
            _metadata.reject(requeue: false)
          end
        end

        logger.info 'Consumer running. Press Ctrl+C to stop.'
        sleep
      rescue Interrupt
        logger.info 'Consumer shutting down...'
        channel.close
        session.close
      end
    end

    private

    def process_message(data)
      Message.create(
        id: data['id'],
        content: data['content'],
        status: 'consumed',
        timestamp: data['timestamp']
      )
    end
  end
end
