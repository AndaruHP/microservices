require 'securerandom'

class ChatMessage
  attr_reader :id, :room, :user, :content, :timestamp

  @@messages = []
  @@mutex = Mutex.new

  def initialize(id:, room:, user:, content:, timestamp:)
    @id = id
    @room = room
    @user = user
    @content = content
    @timestamp = timestamp
  end

  def to_h
    {
      id: @id,
      room: @room,
      user: @user,
      content: @content,
      timestamp: @timestamp
    }
  end

  def self.create(room:, user:, content:, timestamp:)
    msg = new(
      id: SecureRandom.uuid,
      room: room,
      user: user,
      content: content,
      timestamp: timestamp
    )
    @@mutex.synchronize { @@messages << msg }
    msg
  end

  def self.all
    @@mutex.synchronize { @@messages.dup }
  end

  def self.by_room(room)
    @@mutex.synchronize { @@messages.select { |m| m.room == room } }
  end

  def self.clear
    @@mutex.synchronize { @@messages.clear }
  end
end
