const { Pool } = require('pg');

const pool = new Pool({
  host: process.env.DB_HOST || 'localhost',
  port: process.env.DB_PORT || 5432,
  database: process.env.DB_NAME || 'reactive_db',
  user: process.env.DB_USER || 'postgres',
  password: process.env.DB_PASSWORD || 'postgres',
  max: 20,
  idleTimeoutMillis: 30000,
  connectionTimeoutMillis: 2000,
});

pool.on('error', (err) => {
  console.error(`[Repository] Unexpected pool error: ${err.message}`);
});

pool.on('connect', () => {
  console.log('[Repository] Connected to PostgreSQL');
});

async function initialize() {
  const client = await pool.connect();
  try {
    await client.query(`
      CREATE TABLE IF NOT EXISTS users (
        id SERIAL PRIMARY KEY,
        name VARCHAR(255) NOT NULL,
        email VARCHAR(255) UNIQUE NOT NULL,
        age INTEGER,
        created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
      )
    `);
    console.log('[Repository] Users table initialized');
  } finally {
    client.release();
  }
}

async function createUser(name, email, age) {
  const result = await pool.query(
    'INSERT INTO users (name, email, age) VALUES ($1, $2, $3) RETURNING *',
    [name, email, age]
  );
  console.log(`[Repository] User created: ${result.rows[0].id}`);
  return result.rows[0];
}

async function getUserById(id) {
  const result = await pool.query('SELECT * FROM users WHERE id = $1', [id]);
  return result.rows[0] || null;
}

async function getAllUsers() {
  const result = await pool.query('SELECT * FROM users ORDER BY id');
  console.log(`[Repository] Retrieved ${result.rows.length} users`);
  return result.rows;
}

async function updateUser(id, name, email, age) {
  const result = await pool.query(
    'UPDATE users SET name = $1, email = $2, age = $3 WHERE id = $4 RETURNING *',
    [name, email, age, id]
  );
  console.log(`[Repository] User updated: ${id}`);
  return result.rows[0];
}

async function deleteUser(id) {
  const result = await pool.query('DELETE FROM users WHERE id = $1 RETURNING *', [id]);
  console.log(`[Repository] User deleted: ${id}`);
  return result.rows[0];
}

async function searchUsers(query) {
  const result = await pool.query(
    'SELECT * FROM users WHERE name ILIKE $1 OR email ILIKE $1 ORDER BY id',
    [`%${query}%`]
  );
  console.log(`[Repository] Search found ${result.rows.length} users`);
  return result.rows;
}

async function getUserCount() {
  const result = await pool.query('SELECT COUNT(*) FROM users');
  return parseInt(result.rows[0].count);
}

async function bulkCreateUsers(users) {
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const created = [];
    for (const user of users) {
      const result = await client.query(
        'INSERT INTO users (name, email, age) VALUES ($1, $2, $3) RETURNING *',
        [user.name, user.email, user.age]
      );
      created.push(result.rows[0]);
    }
    await client.query('COMMIT');
    console.log(`[Repository] Bulk created ${created.length} users`);
    return created;
  } catch (error) {
    await client.query('ROLLBACK');
    throw error;
  } finally {
    client.release();
  }
}

function getUserStream() {
  return pool.query('SELECT * FROM users ORDER BY id');
}

module.exports = {
  initialize,
  createUser,
  getUserById,
  getAllUsers,
  updateUser,
  deleteUser,
  searchUsers,
  getUserCount,
  bulkCreateUsers,
  getUserStream,
  pool
};
