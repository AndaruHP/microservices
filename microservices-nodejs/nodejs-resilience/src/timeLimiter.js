async function withTimeout(fn, timeoutMs = 5000) {
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => {
      reject(new Error(`Operation timed out after ${timeoutMs}ms`));
    }, timeoutMs);

    fn()
      .then((result) => {
        clearTimeout(timer);
        console.log(`[TimeLimiter] Completed within ${timeoutMs}ms`);
        resolve(result);
      })
      .catch((error) => {
        clearTimeout(timer);
        console.error(`[TimeLimiter] Error: ${error.message}`);
        reject(error);
      });
  });
}

module.exports = { withTimeout };
