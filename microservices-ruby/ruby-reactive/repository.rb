require_relative "database"
require_relative "models"

class UserRepository
  def initialize(database)
    @database = database
  end

  def create(name, email, age)
    @database.with_connection do |conn|
      result = conn.exec_params(
        "INSERT INTO users (name, email, age) VALUES ($1, $2, $3) RETURNING *",
        [name, email, age]
      )
      User.from_row(result.first)
    end
  end

  def find_by_id(id)
    @database.with_connection do |conn|
      result = conn.exec_params("SELECT * FROM users WHERE id = $1", [id])
      User.from_row(result.first) if result.ntuples > 0
    end
  end

  def find_all
    @database.with_connection do |conn|
      result = conn.exec("SELECT * FROM users ORDER BY id")
      result.map { |row| User.from_row(row) }
    end
  end

  def search(term)
    @database.with_connection do |conn|
      result = conn.exec_params(
        "SELECT * FROM users WHERE name ILIKE $1 OR email ILIKE $2",
        ["%#{term}%", "%#{term}%"]
      )
      result.map { |row| User.from_row(row) }
    end
  end

  def update(id, name, email, age)
    @database.with_connection do |conn|
      result = conn.exec_params(
        "UPDATE users SET name = $1, email = $2, age = $3 WHERE id = $4 RETURNING *",
        [name, email, age, id]
      )
      User.from_row(result.first) if result.ntuples > 0
    end
  end

  def delete(id)
    @database.with_connection do |conn|
      result = conn.exec_params("DELETE FROM users WHERE id = $1 RETURNING *", [id])
      result.ntuples > 0
    end
  end

  def count
    @database.with_connection do |conn|
      result = conn.exec("SELECT COUNT(*) as count FROM users")
      result.first["count"].to_i
    end
  end

  def bulk_create(users)
    @database.with_connection do |conn|
      conn.exec("BEGIN")
      created = []
      begin
        users.each do |u|
          result = conn.exec_params(
            "INSERT INTO users (name, email, age) VALUES ($1, $2, $3) RETURNING *",
            [u[:name], u[:email], u[:age]]
          )
          created << User.from_row(result.first)
        end
        conn.exec("COMMIT")
        created
      rescue => e
        conn.exec("ROLLBACK")
        raise e
      end
    end
  end
end
