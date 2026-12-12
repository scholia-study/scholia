-- Set once the user uploads or removes an avatar themselves; OAuth logins
-- then stop overwriting `avatar_url` with the provider's photo.
ALTER TABLE users ADD COLUMN avatar_custom BOOLEAN NOT NULL DEFAULT false;
