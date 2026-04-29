require "async"

class UserHandler
  def initialize(user_service)
    @user_service = user_service
  end

  def async_create(name, email, age)
    Async do |task|
      puts "[UserHandler] Async creating user: #{name}"
      task.sleep(0.01)
      @user_service.create(name, email, age)
    end
  end

  def async_search(term)
    Async do |task|
      puts "[UserHandler] Async searching: #{term}"
      task.sleep(0.01)
      @user_service.search(term)
    end
  end

  def async_count
    Async do |task|
      puts "[UserHandler] Async counting users"
      task.sleep(0.01)
      @user_service.count
    end
  end

  def stream_users
    Enumerator.new do |yielder|
      users = @user_service.find_all
      users.each do |user|
        yielder.yield(user.to_h)
      end
    end
  end

  def stream_with_backpressure(max_items)
    Enumerator.new do |yielder|
      users = @user_service.find_all
      count = 0
      users.each do |user|
        break if count >= max_items
        yielder.yield(user.to_h)
        count += 1
        puts "[UserHandler] Backpressure: yielded #{count}/#{max_items}"
      end
    end
  end
end
