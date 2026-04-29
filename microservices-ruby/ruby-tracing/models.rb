class Order
  attr_reader :id, :customer, :product, :amount, :status, :created_at

  def initialize(id:, customer:, product:, amount:, status:, created_at:)
    @id = id
    @customer = customer
    @product = product
    @amount = amount
    @status = status
    @created_at = created_at
  end

  def to_h
    {
      id: @id,
      customer: @customer,
      product: @product,
      amount: @amount,
      status: @status,
      created_at: @created_at
    }
  end
end
