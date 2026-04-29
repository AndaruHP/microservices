package main

import (
	"context"
	"fmt"
	"log/slog"
	"sync"
)

type UserService struct {
	repo *UserRepository
}

func NewUserService(repo *UserRepository) *UserService {
	return &UserService{repo: repo}
}

func (s *UserService) Create(ctx context.Context, req CreateUserRequest) (*User, error) {
	user := &User{
		Name:  req.Name,
		Email: req.Email,
		Age:   req.Age,
	}

	if err := s.repo.Create(ctx, user); err != nil {
		slog.Error("Failed to create user", "error", err)
		return nil, fmt.Errorf("failed to create user: %w", err)
	}

	return user, nil
}

func (s *UserService) GetByID(ctx context.Context, id int64) (*User, error) {
	return s.repo.GetByID(ctx, id)
}

func (s *UserService) Update(ctx context.Context, id int64, req UpdateUserRequest) (*User, error) {
	user, err := s.repo.GetByID(ctx, id)
	if err != nil {
		return nil, fmt.Errorf("user not found: %w", err)
	}

	if req.Name != nil {
		user.Name = *req.Name
	}
	if req.Email != nil {
		user.Email = *req.Email
	}
	if req.Age != nil {
		user.Age = *req.Age
	}

	if err := s.repo.Update(ctx, user); err != nil {
		return nil, fmt.Errorf("failed to update user: %w", err)
	}

	return user, nil
}

func (s *UserService) Delete(ctx context.Context, id int64) error {
	return s.repo.Delete(ctx, id)
}

func (s *UserService) Search(ctx context.Context, query *UserSearchQuery) ([]User, error) {
	if query.Limit <= 0 {
		query.Limit = 20
	}
	if query.Offset < 0 {
		query.Offset = 0
	}
	return s.repo.Search(ctx, query)
}

func (s *UserService) Count(ctx context.Context) (int, error) {
	return s.repo.Count(ctx)
}

func (s *UserService) StreamAll(ctx context.Context) (<-chan User, error) {
	return s.repo.StreamAll(ctx)
}

func (s *UserService) BulkCreate(ctx context.Context, reqs []CreateUserRequest) (*BulkCreateResponse, error) {
	var wg sync.WaitGroup
	var mu sync.Mutex
	response := &BulkCreateResponse{}

	semaphore := make(chan struct{}, 5)

	for _, req := range reqs {
		wg.Add(1)
		go func(r CreateUserRequest) {
			defer wg.Done()
			semaphore <- struct{}{}
			defer func() { <-semaphore }()

			user, err := s.Create(ctx, r)
			mu.Lock()
			defer mu.Unlock()

			if err != nil {
				response.Errors = append(response.Errors, fmt.Sprintf("failed to create %s: %v", r.Name, err))
			} else {
				response.Created = append(response.Created, *user)
			}
		}(req)
	}

	wg.Wait()
	return response, nil
}
