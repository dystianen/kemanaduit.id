-- The web app keeps `timezone` in sync with the device's zone unless the user picked one.
ALTER TABLE users ADD COLUMN timezone_auto BOOLEAN NOT NULL DEFAULT TRUE;
