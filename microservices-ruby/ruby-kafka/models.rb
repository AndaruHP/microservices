require 'securerandom'

class Order
  attr_reader :id, :item, :status, :timestamp

  @@orders = []
  @@mutex = Mutex.new

  def initialize(id:, item:, status:, timestamp:)
    @id = id
    @item = item
    @status = status
    @timestamp = timestamp
  end

  def to_h
    {
      id: @id,
      item: @item,
      status: @status,
      timestamp: @timestamp
    }
  end

  def self.create(id:, item:, status:, timestamp:)
    order = new(id: id, item: item, status: status, timestamp: timestamp)
    @@mutex.synchronize { @@orders << order }
    order
  end

  def self.all
    @@mutex.synchronize { @@orders.dup }
  end

  def self.clear
    @@mutex.synchronize { @@orders.clear }
  end

  def self.find(id)
    @@mutex.synchronize { @@orders.find { |o| o.id == id } }
  end
end
