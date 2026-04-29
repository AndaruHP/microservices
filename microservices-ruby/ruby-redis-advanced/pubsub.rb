require_relative "redis_config"
require "json"

class PubSubService
  def initialize
    @subscribers = {}
  end

  def publish(channel, message)
    redis = get_redis
    payload = { channel: channel, message: message, timestamp: Time.now.utc.iso8601 }
    redis.publish(channel, payload.to_json)
    puts "[PubSub] Published to #{channel}: #{message}"
    { published: true, channel: channel, message: message }
  end

  def subscribe(channel, &block)
    puts "[PubSub] Subscribing to #{channel}"
    redis = get_redis

    Thread.new do
      redis.subscribe(channel) do |on|
        on.message do |ch, msg|
          data = JSON.parse(msg)
          puts "[PubSub] Received on #{ch}: #{data["message"]}"
          yield(data) if block_given?
        end
      end
    end
  end

  def notify(channel, message)
    publish(channel, message)
  end
end
