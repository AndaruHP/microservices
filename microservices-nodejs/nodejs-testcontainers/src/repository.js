const { Pool } = require('pg');

let pool = null;

function initPool(connectionString) {
  pool = new Pool({ connectionString });
  console.log('Database connection pool initialized');
}

async function createTable() {
  const client = await pool.connect();
  try {
    await client.query(`
      CREATE TABLE IF NOT EXISTS products (
        id VARCHAR(255) PRIMARY KEY,
        name VARCHAR(255) NOT NULL,
        price DECIMAL(10,2) NOT NULL,
        category VARCHAR(255) DEFAULT 'general',
        created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
      )
    `);
    console.log('Products table created');
  } finally {
    client.release();
  }
}

async function save(product) {
  const client = await pool.connect();
  try {
    await client.query(
      `INSERT INTO products (id, name, price, category, created_at)
       VALUES ($1, $2, $3, $4, $5)
       ON CONFLICT (id) DO UPDATE SET name=$2, price=$3, category=$4`,
      [product.id, product.name, product.price, product.category, product.createdAt]
    );
    return product;
  } finally {
    client.release();
  }
}

async function findById(id) {
  const client = await pool.connect();
  try {
    const result = await client.query('SELECT * FROM products WHERE id = $1', [id]);
    if (result.rows.length === 0) return null;
    return {
      id: result.rows[0].id,
      name: result.rows[0].name,
      price: parseFloat(result.rows[0].price),
      category: result.rows[0].category,
      createdAt: result.rows[0].created_at
    };
  } finally {
    client.release();
  }
}

async function deleteById(id) {
  const client = await pool.connect();
  try {
    await client.query('DELETE FROM products WHERE id = $1', [id]);
  } finally {
    client.release();
  }
}

async function close() {
  if (pool) {
    await pool.end();
    console.log('Database connection pool closed');
  }
}

module.exports = { initPool, createTable, save, findById, deleteById, close };
