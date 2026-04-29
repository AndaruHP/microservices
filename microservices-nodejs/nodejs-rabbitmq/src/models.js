function validateMessage(data) {
  if (!data || typeof data.content !== "string" || !data.content.trim()) {
    return { error: new Error('"content" is required and must be a string') };
  }
  return { value: data };
}

module.exports = { validateMessage };
