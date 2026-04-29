package main

type Route struct {
	PathPrefix string `json:"path_prefix"`
	TargetURL  string `json:"target_url"`
}

type GatewayConfig struct {
	Routes      []Route `json:"routes"`
	RateLimit   int     `json:"rate_limit"`
	CircuitBreak struct {
		Threshold int `json:"threshold"`
		Timeout   int `json:"timeout"`
	} `json:"circuit_breaker"`
}

func DefaultConfig() GatewayConfig {
	cfg := GatewayConfig{
		RateLimit: 100,
	}
	cfg.CircuitBreak.Threshold = 5
	cfg.CircuitBreak.Timeout = 30

	cfg.Routes = []Route{
		{PathPrefix: "/api/orders", TargetURL: "http://localhost:8081"},
		{PathPrefix: "/api/users", TargetURL: "http://localhost:8082"},
		{PathPrefix: "/api/products", TargetURL: "http://localhost:8083"},
	}
	return cfg
}
