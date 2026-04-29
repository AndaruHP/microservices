function grpcInterceptor(handlerCall, next) {
  const methodName = handlerCall.getMethod();
  const startDate = new Date();
  console.log(`[Interceptor] → ${methodName}`);

  const nextHandler = next(handlerCall);

  const originalStart = nextHandler.start;
  nextHandler.start = function (responseStream, metadataAndNext) {
    const wrappedNext = function (metadata) {
      const elapsed = new Date() - startDate;
      console.log(`[Interceptor] ← ${methodName} (${elapsed}ms)`);
      return metadataAndNext(metadata);
    };
    return originalStart.call(this, responseStream, wrappedNext);
  };

  return nextHandler;
}

module.exports = { grpcInterceptor };
