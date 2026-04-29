const rateLimit = require("express-rate-limit");

const rateLimiter = rateLimit({
  windowMs: 60 * 1000,
  max: 30,
  standardHeaders: true,
  legacyHeaders: false,
  handler: (req, res) => {
    console.log(`Rate limit exceeded for ${req.ip}`);
    res.status(429).json({
      error: "Too Many Requests",
      message: "Rate limit exceeded. Try again later.",
    });
  },
});

class CircuitBreaker {
  constructor(name, threshold = 5, timeout = 30000) {
    this.name = name;
    this.threshold = threshold;
    this.timeout = timeout;
    this.failureCount = 0;
    this.state = "CLOSED";
    this.lastFailureTime = null;
  }

  async execute(fn) {
    if (this.state === "OPEN") {
      const elapsed = Date.now() - this.lastFailureTime;
      if (elapsed > this.timeout) {
        console.log(`CircuitBreaker [${this.name}]: HALF_OPEN`);
        this.state = "HALF_OPEN";
      } else {
        throw new Error(`Circuit breaker OPEN for ${this.name}`);
      }
    }

    try {
      const result = await fn();
      this.onSuccess();
      return result;
    } catch (err) {
      this.onFailure();
      throw err;
    }
  }

  onSuccess() {
    this.failureCount = 0;
    if (this.state === "HALF_OPEN") {
      console.log(`CircuitBreaker [${this.name}]: CLOSED`);
    }
    this.state = "CLOSED";
  }

  onFailure() {
    this.failureCount++;
    this.lastFailureTime = Date.now();
    if (this.failureCount >= this.threshold) {
      console.log(`CircuitBreaker [${this.name}]: OPEN (failures: ${this.failureCount})`);
      this.state = "OPEN";
    }
  }

  getState() {
    return this.state;
  }
}

module.exports = { rateLimiter, CircuitBreaker };
