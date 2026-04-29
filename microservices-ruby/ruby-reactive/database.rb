require "pg"
require "json"

class Database
  def initialize
    @connection_params = {
      host: ENV.fetch("DB_HOST", "localhost"),
      port: ENV.fetch("DB_PORT", "5432"),
      dbname: ENV.fetch("DB_NAME", "reactive_db"),
      user: ENV.fetch("DB_USER", "postgres"),
      password: ENV.fetch("DB_PASSWORD", "postgres")
    }
  end

  def connect
    PG.connect(@connection_params)
  end

  def setup
    conn = connect
    conn.exec(<<-SQL)
      CREATE TABLE IF NOT EXISTS users (
        id SERIAL PRIMARY KEY,
        name VARCHAR(255) NOT NULL,
        email VARCHAR(255) UNIQUE NOT NULL,
        age INTEGER,
        created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
      )
    SQL
    puts "[Database] Table 'users' ready"
    conn.close
  rescue PG::ConnectionBad => e
    puts "[Database] Connection failed: #{e.message}"
    raise
  end

  def with_connection
    conn = connect
    begin
      yield conn
    ensure
      conn.close
    end
  end
end
