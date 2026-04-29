package main

type Config struct {
	AMQPURL       string
	Exchange      string
	Queue         string
	DLXExchange   string
	DLXQueue      string
	DLXRoutingKey string
}

func DefaultConfig() Config {
	return Config{
		AMQPURL:       "amqp://guest:guest@localhost:5672/",
		Exchange:      "order-exchange",
		Queue:         "order-queue",
		DLXExchange:   "order-dlx",
		DLXQueue:      "order-dlq",
		DLXRoutingKey: "order.dlq",
	}
}
