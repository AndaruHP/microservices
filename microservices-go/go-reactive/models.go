package main

import (
	"time"
)

type User struct {
	ID        int64     `json:"id"`
	Name      string    `json:"name"`
	Email     string    `json:"email"`
	Age       int       `json:"age"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`
}

type CreateUserRequest struct {
	Name  string `json:"name" binding:"required"`
	Email string `json:"email" binding:"required,email"`
	Age   int    `json:"age" binding:"required,gte=0,lte=150"`
}

type UpdateUserRequest struct {
	Name  *string `json:"name"`
	Email *string `json:"email" binding:"email"`
	Age   *int    `json:"age" binding:"gte=0,lte=150"`
}

type UserSearchQuery struct {
	Name  string `form:"name"`
	Email string `form:"email"`
	MinAge int   `form:"min_age"`
	MaxAge int   `form:"max_age"`
	Limit  int   `form:"limit"`
	Offset int   `form:"offset"`
}

type StreamMessage struct {
	Type string      `json:"type"`
	Data interface{} `json:"data"`
}

type BulkCreateRequest struct {
	Users []CreateUserRequest `json:"users" binding:"required,min=1"`
}

type BulkCreateResponse struct {
	Created []User   `json:"created"`
	Errors  []string `json:"errors,omitempty"`
}
