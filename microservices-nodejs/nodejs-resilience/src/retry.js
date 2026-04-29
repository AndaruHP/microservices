async function retry(fn, maxRetries = 3, delayMs = 1000) {
  let lastError;

  for (let attempt = 1; attempt <= maxRetries; attempt++) {
    try {
      const result = await fn();
      console.log(`[Retry] Success on attempt ${attempt}`);
      return result;
    } catch (error) {
      lastError = error;
      console.log(`[Retry] Attempt ${attempt}/${maxRetries} failed: ${error.message}`);

      if (attempt < maxRetries) {
        const backoff = delayMs * Math.pow(2, attempt - 1);
        console.log(`[Retry] Waiting ${backoff}ms before retry...`);
        await new Promise(resolve => setTimeout(resolve, backoff));
      }
    }
  }

  console.error(`[Retry] All ${maxRetries} attempts failed`);
  throw lastError;
}

module.exports = { retry };
