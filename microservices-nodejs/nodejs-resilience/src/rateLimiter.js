class RateLimiter {
  constructor(maxRequests, windowMs) {
    this.maxRequests = maxRequests;
    this.windowMs = windowMs;
    this.requests = [];
  }

  async execute(fn) {
    const now = Date.now();
    this.requests = this.requests.filter(t => t > now - this.windowMs);

    if (this.requests.length >= this.maxRequests) {
      console.log(`[RateLimiter] Limit exceeded (${this.requests.length}/${this.maxRequests})`);
      throw new Error('Rate limit exceeded');
    }

    this.requests.push(now);
    try {
      const result = await fn();
      console.log(`[RateLimiter] Request allowed (${this.requests.length}/${this.maxRequests})`);
      return result;
    } catch (error) {
      console.error(`[RateLimiter] Error: ${error.message}`);
      throw error;
    }
  }

  getStats() {
    const now = Date.now();
    const active = this.requests.filter(t => t > now - this.windowMs).length;
    return {
      maxRequests: this.maxRequests,
      windowMs: this.windowMs,
      current: active,
      remaining: Math.max(0, this.maxRequests - active)
    };
  }
}

const rateLimiter = new RateLimiter(10, 60000);

async function executeRateLimited(fn) {
  return rateLimiter.execute(fn);
}

module.exports = { executeRateLimited, rateLimiter };
