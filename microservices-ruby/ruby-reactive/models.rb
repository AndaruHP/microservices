class User
  attr_reader :id, :name, :email, :age, :created_at

  def initialize(id:, name:, email:, age:, created_at: nil)
    @id = id
    @name = name
    @email = email
    @age = age
    @created_at = created_at || Time.now.utc.iso8601
  end

  def to_h
    { id: @id, name: @name, email: @email, age: @age, created_at: @created_at }
  end

  def self.from_row(row)
    new(
      id: row["id"].to_i,
      name: row["name"],
      email: row["email"],
      age: row["age"]&.to_i,
      created_at: row["created_at"]
    )
  end
end
