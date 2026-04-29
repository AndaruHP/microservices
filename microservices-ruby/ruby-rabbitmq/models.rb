require 'securerandom'

class Message
  attr_reader :id, :content, :status, :timestamp

  @@messages = []
  @@mutex = Mutex.new

  def initialize(id:, content:, status:, timestamp:)
    @id = id
    @content = content
    @status = status
    @timestamp = timestamp
  end

  def to_h
    {
      id: @id,
      content: @content,
      status: @status,
      timestamp: @timestamp
    }
  end

  def self.create(id:, content:, status:, timestamp:)
    msg = new(id: id, content: content, status: status, timestamp: timestamp)
    @@mutex.synchronize { @@messages << msg }
    msg
  end

  def self.all
    @@mutex.synchronize { @@messages.dup }
  end

  def self.clear
    @@mutex.synchronize { @@messages.clear }
  end

  def self.find(id)
    @@mutex.synchronize { @@messages.find { |m| m.id == id } }
  end
end
