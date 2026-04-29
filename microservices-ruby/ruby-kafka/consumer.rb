require 'kafka'
require 'json'
require 'logger'

class KafkaConsumer
  TOPIC = 'order-events'
  GROUP_ID = 'order-consumer-group'
  BROKERS = ENV.fetch('KAFKA_BROKERS', 'kafka://localhost:9092')

  class << self
    def consume
      logger = Logger.new($stdout)
      logger.progname = 'kafka-consumer'

      client = Kafka.new(
        [BROKERS.sub('kafka://', '')],
        logger: logger,
        client_id: 'order-consumer'
      )

      consumer = client.consumer(GROUP_ID)

      consumer.subscribe(TOPIC)

      logger.info "Consumer started, listening on topic: #{TOPIC}"

      consumer.each_message do |message|
        begin
          data = JSON.parse(message.value)
          logger.info "Received message: [#{message.topic}/#{message.partition}] " \
                      "offset=#{message.offset} key=#{message.key} value=#{data}"

          process_message(data)

          consumer.commit('order-events')
        rescue JSON::ParserError => e
          logger.error "Invalid JSON: #{e.message}"
        rescue StandardError => e
          logger.error "Error processing message: #{e.message}"
        end
      end
    rescue Interrupt
      logger.info 'Consumer shutting down...'
      consumer&.shutdown
    end

    private

    def process_message(data)
      Order.create(
        id: data['id'],
        item: data['item'],
        status: data['status'],
        timestamp: data['timestamp']
      )
    end
  end
end
