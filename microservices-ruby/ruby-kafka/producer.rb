require 'kafka'
require 'logger'
require 'json'

class KafkaProducer
  TOPIC = 'order-events'
  BROKERS = ENV.fetch('KAFKA_BROKERS', 'kafka://localhost:9092')

  class << self
    def produce(message)
      client = kafka_client
      producer = client.async_producer

      producer.produce(JSON.generate(message), topic: TOPIC)
      producer.deliver_messages

      true
    rescue StandardError => e
      raise "Kafka produce error: #{e.message}"
    end

    def connected?
      begin
        kafka_client.partitions_for(TOPIC)
        true
      rescue StandardError
        false
      end
    end

    def shutdown
      @producer&.shutdown
      @client&.close
    end

    private

    def kafka_client
      @client ||= Kafka.new(
        [BROKERS.sub('kafka://', '')],
        logger: Logger.new($stdout),
        client_id: 'order-producer'
      )
    end
  end
end
