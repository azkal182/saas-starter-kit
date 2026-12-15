-- Foundation objects are private by default; future modules must grant only
-- the runtime privileges they explicitly need.
REVOKE ALL ON SCHEMA foundation FROM PUBLIC;
