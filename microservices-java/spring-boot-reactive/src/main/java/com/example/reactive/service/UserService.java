package com.example.reactive.service;

import com.example.reactive.model.User;
import com.example.reactive.repository.UserRepository;
import lombok.RequiredArgsConstructor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.stereotype.Service;
import reactor.core.publisher.Flux;
import reactor.core.publisher.Mono;

import java.time.Duration;
import java.util.List;

@Service
@RequiredArgsConstructor
@Slf4j
public class UserService {

    private final UserRepository userRepository;

    public Mono<User> createUser(User user) {
        log.info("Creating user: {}", user.name());
        return userRepository.save(user);
    }

    public Mono<User> getUserById(Long id) {
        log.info("Getting user by id: {}", id);
        return userRepository.findById(id);
    }

    public Flux<User> getAllUsers() {
        log.info("Getting all users");
        return userRepository.findAll();
    }

    public Mono<User> updateUser(Long id, User user) {
        log.info("Updating user: {}", id);
        return userRepository.findById(id)
            .flatMap(existing -> {
                User updated = new User(existing.id(), user.name(), user.email());
                return userRepository.save(updated);
            });
    }

    public Mono<Void> deleteUser(Long id) {
        log.info("Deleting user: {}", id);
        return userRepository.deleteById(id);
    }

    public Flux<User> searchUsers(String keyword) {
        log.info("Searching users by keyword: {}", keyword);
        return userRepository.searchByName("%" + keyword + "%");
    }

    public Flux<User> getUsersWithBackpressure() {
        return userRepository.findAll()
            .delayElements(Duration.ofMillis(100))
            .onBackpressureBuffer(1000, dropped ->
                log.warn("Dropped {} users due to backpressure", dropped));
    }

    public Mono<Long> getUserCount() {
        return userRepository.count();
    }

    public Flux<User> createBulkUsers(List<User> users) {
        return Flux.fromIterable(users)
            .flatMap(user -> userRepository.save(user), 5)
            .doOnNext(u -> log.info("Created user: {}", u.name()));
    }
}
