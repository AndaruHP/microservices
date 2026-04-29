const redis = require('./redisConfig');

const RATE_LIMIT_PREFIX = 'ratelimit:';

class RateLimiter {
  static async check(clientId, maxRequests, windowMs) {
    const key = `${RATE_LIMIT_PREFIX}${clientId}`;
    const now = Date.now();
    const windowStart = now - windowMs;

    await redis.zremrangebyscore(key, 0, windowStart);

    const currentCount = await redis.zcard(key);

    if (currentCount >= maxRequests) {
      console.log(`[RateLimiter] Rate limit exceeded for ${clientId}: ${currentCount}/${maxRequests}`);
      return { allowed: false, remaining: 0, resetAt: now + windowMs };
    }

    await redis.zadd(key, now, `${now}-${Math.random()}`);
    await redis.expire(key, Math.ceil(windowMs / 1000) + 1);

    const remaining = maxRequests - currentCount - 1;
    console.log(`[RateLimiter] Request allowed for ${clientId}: ${remaining} remaining`);
    return { allowed: true, remaining, resetAt: now + windowMs };
  }

  static async getRemaining(clientId, maxRequests, windowMs) {
    const key = `${RATE_LIMIT_PREFIX}${clientId}`;
    const now = Date.now();
    const windowStart = now - windowMs;

    await redis.zremrangebyscore(key, 0, windowStart);
    const currentCount = await redis.zcard(key);
    return Math.max(0, maxRequests - currentCount);
  }
}

module.exports = { RateLimiter };
