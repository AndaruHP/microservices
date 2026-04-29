class Repository
  def initialize
    @store = {}
    @counter = 0
    @mutex = Mutex.new
  end

  def save(product)
    @mutex.synchronize do
      if product.id.nil?
        @counter += 1
        product.id = @counter
      end
      @store[product.id] = product
      product
    end
  end

  def find(id)
    @store[id.to_s]
  end

  def delete(id)
    @store.delete(id.to_s)
  end

  def all
    @store.values
  end
end
