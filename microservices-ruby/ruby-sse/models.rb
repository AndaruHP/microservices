Event = Struct.new(:id, :type, :payload, :timestamp, keyword_init: true) do
  def to_h
    { id: id, type: type, payload: payload, timestamp: timestamp }
  end
end
