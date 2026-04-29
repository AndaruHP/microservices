module RabbitMQConfig
  HOST = ENV.fetch('RABBITMQ_HOST', 'localhost')
  PORT = ENV.fetch('RABBITMQ_PORT', '5672').to_i
  VHOST = ENV.fetch('RABBITMQ_VHOST', '/')
  USER = ENV.fetch('RABBITMQ_USER', 'guest')
  PASS = ENV.fetch('RABBITMQ_PASS', 'guest')

  EXCHANGE_NAME = 'order.exchange'
  EXCHANGE_TYPE = 'topic'

  QUEUE_NAME = 'order.queue'
  ROUTING_KEY = 'order.*'

  DLX_EXCHANGE = 'dlx.exchange'
  DLX_QUEUE = 'dlq.queue'
  DLX_ROUTING_KEY = 'dlq.#'
end
