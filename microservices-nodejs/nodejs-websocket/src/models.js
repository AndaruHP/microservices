function validateRoom(data) {
  if (!data || typeof data.name !== "string" || !data.name.trim()) {
    return { error: new Error('"name" is required and must be a string') };
  }
  return { value: data };
}

module.exports = { validateRoom };
