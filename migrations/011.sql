ALTER TABLE local_account ADD COLUMN profile_image TEXT NOT NULL DEFAULT 'DefaultProfileImage.jpg';
ALTER TABLE local_account ADD COLUMN banner_image TEXT NOT NULL DEFAULT '';
PRAGMA user_version=11;
