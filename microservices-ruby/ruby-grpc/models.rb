require 'securerandom'

class OrderModel
  attr_reader :id, :customer, :item, :quantity, :status, :timestamp

  @@orders = []
  @@mutex = Mutex.new

  def initialize(id:, customer:, item:, quantity:, status:, timestamp:)
    @id = id
    @customer = customer
    @item = item
    @quantity = quantity
    @status = status
    @timestamp = timestamp
  end

  def self.create(customer:, item:, quantity: 1)
    order = new(
      id: SecureRandom.uuid,
      customer: customer,
      item: item,
      quantity: quantity,
      status: 'created',
      timestamp: Time.now.iso8601
    )
    @@mutex.synchronize { @@orders << order }
    order
  end

  def self.all
    @@mutex.synchronize { @@orders.dup }
  end

  def self.by_customer(customer)
    @@mutex.synchronize { @@orders.select { |o| o.customer == customer } }
  end

  def self.find(id)
    @@mutex.synchronize { @@orders.find { |o| o.id == id } }
  end

  def self.clear
    @@mutex.synchronize { @@orders.clear }
  end
end
