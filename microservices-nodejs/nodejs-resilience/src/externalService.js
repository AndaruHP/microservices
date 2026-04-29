let shouldFail = false;
let callCount = 0;

async function call() {
  callCount++;
  console.log(`[ExternalService] Call #${callCount}`);

  if (shouldFail) {
    console.log(`[ExternalService] Simulating failure`);
    throw new Error('External service failure');
  }

  await new Promise(resolve => setTimeout(resolve, 500));
  console.log(`[ExternalService] Success`);
  return { status: 'ok', callCount };
}

function setFailMode(fail) {
  shouldFail = fail;
  console.log(`[ExternalService] Fail mode: ${fail}`);
}

function getCallCount() {
  return callCount;
}

module.exports = { call, setFailMode, getCallCount };
