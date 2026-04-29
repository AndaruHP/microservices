require_relative "repository"

class UserService
  def initialize(repository)
    @repository = repository
  end

  def create(name, email, age)
    validate_email(email)
    @repository.create(name, email, age)
  end

  def find_by_id(id)
    @repository.find_by_id(id)
  end

  def find_all
    @repository.find_all
  end

  def search(term)
    @repository.search(term)
  end

  def update(id, name, email, age)
    validate_email(email)
    @repository.update(id, name, email, age)
  end

  def delete(id)
    @repository.delete(id)
  end

  def count
    @repository.count
  end

  def bulk_create(users_data)
    users_data.map { |u| validate_user_hash(u) }
    @repository.bulk_create(users_data)
  end

  private

  def validate_email(email)
    raise "Invalid email format" unless email =~ /\A[\w+\-.]+@[a-z\d\-]+(\.[a-z\d\-]+)*\.[a-z]+\z/i
  end

  def validate_user_hash(hash)
    raise "Missing name" if hash[:name].nil? || hash[:name].to_s.strip.empty?
    raise "Missing email" if hash[:email].nil?
    raise "Missing age" if hash[:age].nil?
  end
end
