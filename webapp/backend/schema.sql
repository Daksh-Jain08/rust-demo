-- Create tables for the webapp

CREATE TABLE IF NOT EXISTS departments (
    id SERIAL PRIMARY KEY,
    department_code VARCHAR(10) NOT NULL UNIQUE,
    department_name VARCHAR(100) NOT NULL
);

CREATE TABLE IF NOT EXISTS users (
    id SERIAL PRIMARY KEY,
    username VARCHAR(50) NOT NULL UNIQUE,
    password VARCHAR(255) NOT NULL,
    role VARCHAR(20) NOT NULL
);

CREATE TABLE IF NOT EXISTS teachers (
    id SERIAL PRIMARY KEY,
    name VARCHAR(100) NOT NULL,
    age INT NOT NULL,
    department_id INT NOT NULL REFERENCES departments(id),
    user_id INT NOT NULL UNIQUE REFERENCES users(id)
);

CREATE TABLE IF NOT EXISTS students (
    id SERIAL PRIMARY KEY,
    name VARCHAR(100) NOT NULL,
    age INT NOT NULL,
    department_id INT NOT NULL REFERENCES departments(id),
    user_id INT NOT NULL UNIQUE REFERENCES users(id)
);

CREATE TABLE IF NOT EXISTS classes (
    id SERIAL PRIMARY KEY,
    name VARCHAR(100) NOT NULL,
    description TEXT
);

-- many to many: teacher <-> class
CREATE TABLE IF NOT EXISTS teacher_classes (
    teacher_id INT NOT NULL REFERENCES teachers(id),
    class_id INT NOT NULL REFERENCES classes(id),
    PRIMARY KEY (teacher_id, class_id)
);

-- many to many: student <-> class
CREATE TABLE IF NOT EXISTS student_classes (
    student_id INT NOT NULL REFERENCES students(id),
    class_id INT NOT NULL REFERENCES classes(id),
    PRIMARY KEY (student_id, class_id)
);

-- Seed departments
INSERT INTO departments (department_code, department_name) VALUES
    ('CS', 'Computer Science'),
    ('ME', 'Mechanical Engineering'),
    ('EE', 'Electrical Engineering'),
    ('CE', 'Civil Engineering'),
    ('MA', 'Mathematics')
ON CONFLICT (department_code) DO NOTHING;
