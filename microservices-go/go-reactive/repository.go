package main

import (
	"context"
	"fmt"
	"log/slog"
	"strings"

	"database/sql"

	_ "github.com/lib/pq"
)

var db *sql.DB

func InitDB(ctx context.Context) {
	connStr := "host=localhost port=5432 user=postgres password=postgres dbname=reactive_db sslmode=disable"
	var err error
	db, err = sql.Open("postgres", connStr)
	if err != nil {
		slog.Error("Failed to open database", "error", err)
		return
	}

	if err := db.Ping(); err != nil {
		slog.Error("Failed to ping database", "error", err)
		return
	}

	db.SetMaxOpenConns(25)
	db.SetMaxIdleConns(5)

	createTable := `
		CREATE TABLE IF NOT EXISTS users (
			id SERIAL PRIMARY KEY,
			name VARCHAR(255) NOT NULL,
			email VARCHAR(255) UNIQUE NOT NULL,
			age INTEGER NOT NULL,
			created_at TIMESTAMP DEFAULT NOW(),
			updated_at TIMESTAMP DEFAULT NOW()
		);
	`
	if _, err := db.ExecContext(ctx, createTable); err != nil {
		slog.Error("Failed to create table", "error", err)
	}

	slog.Info("Connected to PostgreSQL")
}

func CloseDB() {
	if db != nil {
		db.Close()
	}
}

type UserRepository struct{}

func NewUserRepository() *UserRepository {
	return &UserRepository{}
}

func (r *UserRepository) Create(ctx context.Context, user *User) error {
	query := `INSERT INTO users (name, email, age) VALUES ($1, $2, $3) RETURNING id, created_at, updated_at`
	return db.QueryRowContext(ctx, query, user.Name, user.Email, user.Age).
		Scan(&user.ID, &user.CreatedAt, &user.UpdatedAt)
}

func (r *UserRepository) GetByID(ctx context.Context, id int64) (*User, error) {
	query := `SELECT id, name, email, age, created_at, updated_at FROM users WHERE id = $1`
	user := &User{}
	err := db.QueryRowContext(ctx, query, id).
		Scan(&user.ID, &user.Name, &user.Email, &user.Age, &user.CreatedAt, &user.UpdatedAt)
	if err != nil {
		return nil, err
	}
	return user, nil
}

func (r *UserRepository) Update(ctx context.Context, user *User) error {
	query := `UPDATE users SET name = $1, email = $2, age = $3, updated_at = NOW() WHERE id = $4 RETURNING updated_at`
	return db.QueryRowContext(ctx, query, user.Name, user.Email, user.Age, user.ID).
		Scan(&user.UpdatedAt)
}

func (r *UserRepository) Delete(ctx context.Context, id int64) error {
	query := `DELETE FROM users WHERE id = $1`
	_, err := db.ExecContext(ctx, query, id)
	return err
}

func (r *UserRepository) Search(ctx context.Context, query *UserSearchQuery) ([]User, error) {
	sql := `SELECT id, name, email, age, created_at, updated_at FROM users WHERE 1=1`
	var args []interface{}
	argNum := 1

	if query.Name != "" {
		sql += fmt.Sprintf(" AND name ILIKE $%d", argNum)
		args = append(args, "%"+query.Name+"%")
		argNum++
	}
	if query.Email != "" {
		sql += fmt.Sprintf(" AND email ILIKE $%d", argNum)
		args = append(args, "%"+query.Email+"%")
		argNum++
	}
	if query.MinAge > 0 {
		sql += fmt.Sprintf(" AND age >= $%d", argNum)
		args = append(args, query.MinAge)
		argNum++
	}
	if query.MaxAge > 0 {
		sql += fmt.Sprintf(" AND age <= $%d", argNum)
		args = append(args, query.MaxAge)
		argNum++
	}

	sql += fmt.Sprintf(" ORDER BY id LIMIT $%d OFFSET $%d", argNum, argNum+1)
	args = append(args, query.Limit, query.Offset)

	rows, err := db.QueryContext(ctx, sql, args...)
	if err != nil {
		return nil, err
	}
	defer rows.Close()

	var users []User
	for rows.Next() {
		var u User
		if err := rows.Scan(&u.ID, &u.Name, &u.Email, &u.Age, &u.CreatedAt, &u.UpdatedAt); err != nil {
			return nil, err
		}
		users = append(users, u)
	}
	return users, nil
}

func (r *UserRepository) Count(ctx context.Context) (int, error) {
	var count int
	err := db.QueryRowContext(ctx, `SELECT COUNT(*) FROM users`).Scan(&count)
	return count, err
}

func (r *UserRepository) StreamAll(ctx context.Context) (<-chan User, error) {
	rows, err := db.QueryContext(ctx, `SELECT id, name, email, age, created_at, updated_at FROM users ORDER BY id`)
	if err != nil {
		return nil, err
	}

	ch := make(chan User, 10)
	go func() {
		defer close(ch)
		defer rows.Close()
		for rows.Next() {
			var u User
			if err := rows.Scan(&u.ID, &u.Name, &u.Email, &u.Age, &u.CreatedAt, &u.UpdatedAt); err != nil {
				slog.Error("Error scanning row", "error", err)
				continue
			}
			select {
			case ch <- u:
			case <-ctx.Done():
				return
			}
		}
	}()

	return ch, nil
}

func init() {
	_ = strings.Contains("", "")
}
