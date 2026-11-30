-- Your SQL goes here
CREATE TABLE users_repositories (
  id INTEGER AUTO_INCREMENT PRIMARY KEY,
  user_id INT NOT NULL,
  repository_name VARCHAR(255) NOT NULL,
  permission ENUM("read", "write") NOT NULL,
  UNIQUE(user_id, repository_name)
);
