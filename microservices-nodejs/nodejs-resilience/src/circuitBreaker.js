const CircuitBreaker = require('opossum');

const externalService = require('./externalService');

const circuitBreakerOptions = {
  timeout: 3000,
  errorThresholdPercentage: 50,
  resetTimeout: 10000,
  volumeThreshold: 5
};

const circuitBreaker = new CircuitBreaker(externalService.call, circuitBreakerOptions);

circuitBreaker.on('open', () => {
  console.log('[CircuitBreaker] Circuit OPEN - failing fast');
});

circuitBreaker.on('close', () => {
  console.log('[CircuitBreaker] Circuit CLOSED - normal operation');
});

circuitBreaker.on('halfOpen', () => {
  console.log('[CircuitBreaker] Circuit HALF-OPEN - testing recovery');
});

circuitBreaker.fallback = (error) => {
  console.log(`[CircuitBreaker] Fallback triggered: ${error.message}`);
  return { status: 'fallback', message: 'Service temporarily unavailable' };
};

async function triggerCircuitBreaker() {
  try {
    const result = await circuitBreaker.fire();
    console.log(`[CircuitBreaker] Result: ${JSON.stringify(result)}`);
    return result;
  } catch (error) {
    console.error(`[CircuitBreaker] Error: ${error.message}`);
    throw error;
  }
}

function getStats() {
  const stats = circuitBreaker.stats;
  return {
    failures: stats.failureCount,
    successes: stats.successCount,
    rejects: stats.rejects,
    timeouts: stats.timeouts,
    halfOpen: circuitBreaker.halfOpen,
    open: circuitBreaker.opened,
    fireCount: stats.fireCount,
    total: stats.totalCount
  };
}

module.exports = { triggerCircuitBreaker, getStats, circuitBreaker };
