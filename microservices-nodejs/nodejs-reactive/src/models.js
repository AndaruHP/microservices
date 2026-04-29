class User {
  constructor(name, email, age) {
    this.name = name;
    this.email = email;
    this.age = age;
  }

  validate() {
    const errors = [];
    if (!this.name || this.name.trim().length === 0) {
      errors.push('Name is required');
    }
    if (!this.email || !this.email.includes('@')) {
      errors.push('Valid email is required');
    }
    if (this.age !== undefined && (this.age < 0 || this.age > 150)) {
      errors.push('Age must be between 0 and 150');
    }
    return errors;
  }
}

module.exports = { User };
