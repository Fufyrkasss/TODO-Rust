# TODO-Rust

A simple TODO web application written in Rust using Axum.

The project was created as a learning project to practice backend development with Rust, working with databases, authentication, and HTTP requests.

## Technologies

- Rust
- Axum
- Tokio
- SQLite (rusqlite)
- HTML, CSS, JavaScript
- JWT
- Argon2

## Features

- User registration and login
- Password hashing
- JWT authentication
- User roles (Admin / User)
- Task creation and management
- Personal task lists
- Admin panel for managing tasks and users

## Running locally

Clone the repository:

```bash
git clone https://github.com/Fufyrkasss/TODO-Rust.git
cd TODO-Rust
```

Create a `.env` file:

```env
JWT_SECRET=your_secret_key
ADMIN_LOGIN=admin
ADMIN_PASSWORD=your_password
```

Run the application:

```bash
cargo run
```

The application will be available at `http://127.0.0.1:3000`.

## About

This is a small educational project. Nothing fancy, just a TODO application built to learn Rust and backend development.
