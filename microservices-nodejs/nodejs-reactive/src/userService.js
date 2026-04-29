const repository = require('./repository');

async function createUser(name, email, age) {
  const user = await repository.createUser(name, email, age);
  console.log(`[UserService] Created user: ${user.id}`);
  return user;
}

async function getUser(id) {
  const user = await repository.getUserById(id);
  if (!user) {
    console.log(`[UserService] User not found: ${id}`);
    return null;
  }
  console.log(`[UserService] Retrieved user: ${id}`);
  return user;
}

async function getAllUsers() {
  const users = await repository.getAllUsers();
  console.log(`[UserService] Retrieved ${users.length} users`);
  return users;
}

async function updateUser(id, name, email, age) {
  const user = await repository.updateUser(id, name, email, age);
  if (!user) {
    console.log(`[UserService] User not found for update: ${id}`);
    return null;
  }
  console.log(`[UserService] Updated user: ${id}`);
  return user;
}

async function deleteUser(id) {
  const user = await repository.deleteUser(id);
  if (!user) {
    console.log(`[UserService] User not found for delete: ${id}`);
    return null;
  }
  console.log(`[UserService] Deleted user: ${id}`);
  return user;
}

async function searchUsers(query) {
  const users = await repository.searchUsers(query);
  console.log(`[UserService] Search returned ${users.length} users`);
  return users;
}

async function getUserCount() {
  const count = await repository.getUserCount();
  console.log(`[UserService] Total users: ${count}`);
  return count;
}

async function bulkCreateUsers(users) {
  const created = await repository.bulkCreateUsers(users);
  console.log(`[UserService] Bulk created ${created.length} users`);
  return created;
}

module.exports = {
  createUser,
  getUser,
  getAllUsers,
  updateUser,
  deleteUser,
  searchUsers,
  getUserCount,
  bulkCreateUsers
};
