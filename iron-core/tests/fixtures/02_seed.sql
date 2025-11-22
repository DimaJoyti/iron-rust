-- Test seed data

-- Insert test users
INSERT INTO users (id, username, email, password_hash) VALUES
(1, 'alice', 'alice@example.com', '$2b$12$hash1'),
(2, 'bob', 'bob@example.com', '$2b$12$hash2'),
(3, 'charlie', 'charlie@example.com', '$2b$12$hash3'),
(4, 'inactive_user', 'inactive@example.com', '$2b$12$hash4')
ON CONFLICT (id) DO NOTHING;

-- Set inactive user
UPDATE users SET is_active = false WHERE id = 4;

-- Insert test posts
INSERT INTO posts (id, user_id, title, content, published) VALUES
(1, 1, 'First Post', 'This is the first post content', true),
(2, 1, 'Second Post', 'This is the second post content', true),
(3, 2, 'Bob''s Post', 'Content from Bob', true),
(4, 2, 'Draft Post', 'This is a draft', false),
(5, 3, 'Charlie''s Post', 'Content from Charlie', true)
ON CONFLICT (id) DO NOTHING;

-- Insert test tags
INSERT INTO tags (id, name) VALUES
(1, 'rust'),
(2, 'web'),
(3, 'database'),
(4, 'testing')
ON CONFLICT (id) DO NOTHING;

-- Insert post tags relationships
INSERT INTO post_tags (post_id, tag_id) VALUES
(1, 1),
(1, 2),
(2, 2),
(2, 3),
(3, 1),
(3, 4),
(5, 2),
(5, 3)
ON CONFLICT DO NOTHING;

-- Insert test comments
INSERT INTO comments (id, post_id, user_id, content) VALUES
(1, 1, 2, 'Great post!'),
(2, 1, 3, 'Thanks for sharing'),
(3, 2, 2, 'Interesting'),
(4, 3, 1, 'Nice work Bob'),
(5, 3, 3, 'Agreed!')
ON CONFLICT (id) DO NOTHING;

-- Reset sequences to continue from seed data
SELECT setval('users_id_seq', (SELECT MAX(id) FROM users));
SELECT setval('posts_id_seq', (SELECT MAX(id) FROM posts));
SELECT setval('tags_id_seq', (SELECT MAX(id) FROM tags));
SELECT setval('comments_id_seq', (SELECT MAX(id) FROM comments));
