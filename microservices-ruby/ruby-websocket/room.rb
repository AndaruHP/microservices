require 'securerandom'

class Room
  attr_reader :name, :users

  @@rooms = {}
  @@mutex = Mutex.new

  def initialize(name:)
    @name = name
    @users = {}
  end

  def to_h
    {
      name: @name,
      users: @users.keys,
      user_count: @users.size
    }
  end

  def add_user(user, ws)
    @@mutex.synchronize { @users[user] = ws }
  end

  def remove_user(user, ws)
    @@mutex.synchronize { @users.delete(user) }
  end

  def broadcast(message, exclude = nil)
    msg = JSON.generate(message)
    @users.each do |user, ws|
      next if ws == exclude
      begin
        ws.send(msg)
      rescue StandardError
        # Connection closed
      end
    end
  end

  def self.create(name:)
    room = new(name: name)
    @@mutex.synchronize { @@rooms[name] = room }
    room
  end

  def self.all
    @@mutex.synchronize { @@rooms.values.dup }
  end

  def self.find(name)
    @@mutex.synchronize { @@rooms[name] }
  end

  def self.delete(name)
    @@mutex.synchronize { @@rooms.delete(name) }
  end

  def self.clear
    @@mutex.synchronize { @@rooms.clear }
  end
end
