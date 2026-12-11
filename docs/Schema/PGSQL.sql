-- SQL schema for N-Ops

---------------- Initial Schema for N-Ops ----------------


-- Organization to manage different organizations within N-Ops
CREATE TABLE organization (
    organization_id UUID PRIMARY KEY,
    organization_name VARCHAR(250) UNIQUE NOT NULL, -- Name of the organization (Unique across all organizations)

    -- Metadata about the organization (not indexed)
    organization_info JSONB NOT NULL,
    billing_info JSONB NOT NULL,  -- Billing and GST, SLA and other financial details
    encryption_key TEXT NOT NULL,  -- AES-256-GCM encryption key (Encrypted with Master Key from environment)

    -- Quota for the organization
    allocated_ai_credit BIGINT NOT NULL,  -- Total AI credits allocated to the organization
    utilized_ai_credit BIGINT NOT NULL,  -- AI credits utilized by the organization

    allocated_storage_bytes BIGINT NOT NULL,  -- Total storage allocated to the organization
    utilized_storage_bytes BIGINT NOT NULL,  -- Storage utilized by the organization

    is_active BOOLEAN DEFAULT TRUE NOT NULL,

    -- Limits for the organization
    user_limit INT NOT NULL,     -- Total number of users allowed in the organization
    server_limit INT NOT NULL,   -- Total number of servers allowed in the organization
    workflow_limit INT NOT NULL,   -- Total number of workflows allowed in the organization

    -- Limits for secret keys/stores within the organization (SS - Secret Store)
    ss_project_limit INT NOT NULL,   -- Total number of projects allowed in the organization
    ss_keys_limit INT NOT NULL,      -- Total number of secret keys allowed per project
    ss_notes_limit INT NOT NULL,   -- Total number of notes allowed per project

    -- Meeting room limits within the organization
    meet_room_limit INT NOT NULL,   -- Total number of meeting rooms allowed in the organization
    meet_participant_limit INT NOT NULL,   -- Total number of participants allowed per meeting room

    -- Additional limits can be added here as needed

    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);


-- Tag for categorizing resources within an organization
CREATE TABLE resource_tag (
    tag_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    organization_id UUID NOT NULL REFERENCES organization(organization_id) ON DELETE CASCADE,

    tag_name VARCHAR(50) NOT NULL,
    tag_description TEXT NOT NULL,

    UNIQUE (tag_name, organization_id)  -- Unique tag name per organization
);


-- Commands (Command library)
CREATE TABLE command_template (
    command_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    organization_id UUID NOT NULL REFERENCES organization(organization_id) ON DELETE CASCADE,

    template TEXT NOT NULL, -- Command template pattern or structure (example: "tail -f {path}", "systemctl {status|start|restart} {text}")
    description TEXT,   -- Description of what the command does

    is_streaming BOOLEAN DEFAULT FALSE,    -- Indicates if the command is of streaming type (like: tail -f logs)

    UNIQUE (organization_id, template)
);


-- IP based Geographic Locations (IP range to Country mapping)
CREATE TABLE ip_geo_locations (
    network CIDR PRIMARY KEY,
    country_iso_code TEXT NOT NULL,
    country_name TEXT NOT NULL
);


---------------- Application Users ----------------


-- Application users within an organization
CREATE TABLE app_user (
    user_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    organization_id UUID NOT NULL REFERENCES organization(organization_id) ON DELETE CASCADE,

    user_name VARCHAR(100) NOT NULL UNIQUE,  -- e.g., 'john_doe'
    primary_email VARCHAR(254) UNIQUE NOT NULL,
    display_name VARCHAR(100) NOT NULL,

    -- Anti-phishing secret for the user (Sent with every e-mail) [Encrypted, Max 16 characters]
    anti_phishing_secret TEXT NOT NULL,

    password_hash TEXT NOT NULL,    -- Argon2 hash of the user's password
    user_details JSONB NOT NULL,  -- Just for storing extra info (not indexed)
    ui_info JSONB NOT NULL,  -- e.g., theme, state, etc. (not indexed)

    is_active BOOLEAN DEFAULT TRUE NOT NULL,
    is_email_verified BOOLEAN DEFAULT FALSE NOT NULL,  -- Is email verified

    -- Role assigned to the user within the organization
    role_id BIGINT NOT NULL REFERENCES user_role(role_id) ON DELETE RESTRICT,

    -- Access restriction policy applied to this user
    access_restriction_policy_id BIGINT REFERENCES access_restriction_policy(policy_id) ON DELETE SET NULL,

    has_totp_2fa BOOLEAN DEFAULT FALSE NOT NULL,  -- Is TOTP 2FA enabled for this user
    has_email_2fa BOOLEAN DEFAULT FALSE NOT NULL,  -- Is Email 2FA enabled for this user
    -- Other 2FA methods (Can use same table structure to manage WebAuthn/FIDO2)
    -- WebAuthn -> Touch ID, Face ID, Windows Hello, Android/iOS Biometrics
    -- FIDO2 -> Security keys like YubiKey, etc.

    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    last_login_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,

    UNIQUE (display_name, organization_id)  -- Unique display name per organization
);


---------------- Roles and Policies ----------------


-- Roles within an organization
CREATE TABLE user_role (
    role_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    organization_id UUID NOT NULL REFERENCES organization(organization_id) ON DELETE CASCADE,

    role_name VARCHAR(100) NOT NULL,
    role_description TEXT NOT NULL,

    -- Each role will have Tags associated with it for scoping users, Ref: 'role_tag' table
    -- if not, user accociated with this role will have unrestricted access to all tags
    permissions TEXT[] NOT NULL,    -- e.g., ['user:create', 'user:delete', 'server:read']

    -- Is Admin role (Roles with elevated privileges)
    can_approve_approvals BOOLEAN DEFAULT FALSE NOT NULL,  -- Can the role approve approvals
    can_bypass_approvals BOOLEAN DEFAULT FALSE NOT NULL,  -- Can the role bypass all approvals (Else needs approval)

    -- Linux Users list - Allow only specific Linux users for this role
    allowed_linux_users TEXT[] NOT NULL,  -- List of allowed Linux users for this role

    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,

    UNIQUE (role_name, organization_id)  -- Unique role name per organization
);


-- Role-Tag Many-to-Many relationship (User Role restricted by tags)
CREATE TABLE role_tag (
    role_id BIGINT NOT NULL REFERENCES user_role(role_id) ON DELETE CASCADE,
    tag_id BIGINT NOT NULL REFERENCES resource_tag(tag_id) ON DELETE CASCADE,

    PRIMARY KEY (role_id, tag_id)  -- Composite primary key to ensure uniqueness
);


-- Restriction & Enforcement Policy
CREATE TABLE access_restriction_policy (
    policy_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    organization_id UUID NOT NULL REFERENCES organization(organization_id) ON DELETE CASCADE,

    policy_name VARCHAR(100) NOT NULL,
    policy_description TEXT NOT NULL,

    -- Enforcement Policy (Force certain security measures)
    enforce_totp_2fa BOOLEAN NOT NULL,   -- TODO: After login, make sure that user sets up TOTP 2FA (and verifies it too)
    enforce_email_2fa BOOLEAN NOT NULL,  -- TODO: After login, make sure that user sets up email 2FA (and verifies email too)

    -- Allow Device logins (User can login from apps - Long-lived sessions)
    allow_device_logins BOOLEAN DEFAULT TRUE NOT NULL,  -- Is device login allowed for this user

    -- Restriction Policy
    -- Geographic or IP-based restrictions (Allowed if either IP or Geo matches)
    has_ip_restriction BOOLEAN DEFAULT FALSE NOT NULL,  -- Is IP restriction enabled for this user
    has_geo_restriction BOOLEAN DEFAULT FALSE NOT NULL,  -- Is geographic restriction enabled for this user

    allowed_ips TEXT[] NOT NULL,  -- List of allowed IP addresses for this user
    allowed_geo_locations TEXT[] NOT NULL,  -- List of allowed geographic locations for this user

    UNIQUE (policy_name, organization_id)  -- Unique policy name per organization
);


---------------- App's and Devices ----------------


-- Long-lived sessions for devices
CREATE TABLE device_session (
    session_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES app_user(user_id) ON DELETE CASCADE,  -- User associated with the device session

    device_name VARCHAR(100) NOT NULL,  -- Name of the device
    device_type VARCHAR(50) NOT NULL,   -- Type of the device (e.g., smartphone, tablet, laptop)
    device_identifier VARCHAR(100) NOT NULL,  -- Unique identifier for the device (e.g., UUID, serial number)
    device_details JSONB NOT NULL,  -- Additional details about the device (e.g., OS version, app version)

    -- Refresh token hash for the session
    session_token_hash TEXT NOT NULL,    -- Argon2 hash of the session token

    -- FCM (Firebase Cloud Messaging) token for push notifications
    fcm_token TEXT,

    -- APNS (Apple Push Notification Service) token for push notifications
    apns_token TEXT,

    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    last_accessed_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL, -- If inactive for 7 days, delete the session

    UNIQUE (user_id, device_identifier)  -- Ensure a user cannot have multiple sessions for the same device
);


---------------- Invitations ----------------


-- Invitations for organization membership
CREATE TABLE organization_invitation (
    invitation_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    organization_id UUID NOT NULL REFERENCES organization(organization_id) ON DELETE CASCADE,

    email VARCHAR(254) UNIQUE NOT NULL,
    invitation_notes TEXT,  -- Optional notes or message for the invitation
    invitation_code_hash CHAR(64) UNIQUE NOT NULL, -- HMAC-SHA-256 hash of the invitation code

    role_id BIGINT NOT NULL REFERENCES user_role(role_id) ON DELETE CASCADE,
    access_restriction_policy_id BIGINT REFERENCES access_restriction_policy(policy_id) ON DELETE SET NULL,

    invited_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,    -- Expiration date for the invitation

    CHECK (expires_at > invited_at)  -- Ensure the expiration date is after the invitation date
);


---------------- Servers and its access policies ----------------


-- Servers per organization and their access policies
CREATE TABLE server (
    server_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    organization_id UUID NOT NULL REFERENCES organization(organization_id) ON DELETE CASCADE,
    resource_tag_id BIGINT NOT NULL REFERENCES resource_tag(tag_id) ON DELETE RESTRICT,

    server_name VARCHAR(255) NOT NULL,

    server_access_policy_id BIGINT NOT NULL REFERENCES server_access_policy(policy_id) ON DELETE RESTRICT

    -- Add additional server-specific details as needed (Should be added from the server agent)
);


-- Server access policy related types and tables
CREATE TYPE command_execution_mode AS ENUM (
    'ALLOW_ALL',    -- Allow all command executions (Even added in future)
    'BLOCK_ALL',    -- Block all command executions
    'SELECTIVE'     -- Allow only selective command executions based on server_policy <-> command_template association
);


-- Server access policy (per server)
CREATE TABLE server_access_policy (
    policy_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    organization_id UUID NOT NULL REFERENCES organization(organization_id) ON DELETE CASCADE,

    policy_name VARCHAR(255) NOT NULL,
    policy_description TEXT NOT NULL,

    command_execution_policy_mode command_execution_mode NOT NULL,  -- Type of command policy
    interactive_shell_policy JSONB NOT NULL,  -- Policy for interactive shell access (SSH kind from UI)
    server_metrics_policy JSONB NOT NULL,  -- Policy for server metrics collection (Real time)
    file_system_access_policy JSONB NOT NULL,  -- Policy for file access and management
    server_logs_access_policy JSONB NOT NULL,  -- Policy for server logging
    server_process_management_policy JSONB NOT NULL,  -- Policy for server processes management
    system_service_management_policy JSONB NOT NULL,  -- Policy for server services management (system services)
    cron_job_management_policy JSONB NOT NULL,  -- Policy for server cron jobs management
    firewall_management_policy JSONB NOT NULL,  -- Policy for server firewall management
    ssh_key_management_policy JSONB NOT NULL,  -- Policy for server SSH key management
    container_management_policy JSONB NOT NULL,  -- Policy for server container management

    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,

    UNIQUE (organization_id, policy_name)   -- Ensure that each organization has unique policy names
);


-- Server policy association with commands
CREATE TABLE server_access_policy_commands (
    server_access_policy_id BIGINT NOT NULL REFERENCES server_access_policy(policy_id) ON DELETE CASCADE,
    command_id BIGINT NOT NULL REFERENCES command_template(command_id) ON DELETE CASCADE,

    requires_approval BOOLEAN NOT NULL DEFAULT FALSE,  -- Indicates if this command requires approval under the policy

    PRIMARY KEY (server_access_policy_id, command_id)
);


---------------- Vault Services (SS - Secret Store) ----------------


-- Vault Project (SS - Secret Store)
CREATE TABLE vault_project (
    project_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    organization_id UUID NOT NULL REFERENCES organization(organization_id) ON DELETE CASCADE,

    project_name VARCHAR(100) NOT NULL,
    details JSONB NOT NULL,  -- Additional details for the vault project

    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,

    UNIQUE (project_name, organization_id)
);


-- Vault Project Service Secret Keys store (Environment variables)
CREATE TABLE vault_secret_keys (
    secret_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    project_id BIGINT NOT NULL REFERENCES vault_project(project_id) ON DELETE CASCADE,

    secret_name VARCHAR(100) NOT NULL,
    current_version BIGINT NOT NULL DEFAULT 1,  -- Current version that is in use

    -- Associated resource tag for the secret key (Only one tag can be associated per secret key)
    resource_tag BIGINT NOT NULL REFERENCES resource_tag(tag_id) ON DELETE RESTRICT,

    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,

    -- Unique secret name per project and resource tag combination
    UNIQUE (project_id, resource_tag, secret_name)
);


-- Vault Project Service Secret Key Versions (Can not edit once created)
CREATE TABLE vault_secret_key_versions (
    secret_id BIGINT NOT NULL REFERENCES vault_secret_keys(secret_id) ON DELETE CASCADE,
    version_number BIGINT NOT NULL,  -- Version number of the secret key
    -- TODO: Version number is not BigInt. That is too much for normal usage, using SMALLINT instead

    -- Indicates if the secret value is hidden from the UI or logs
    is_hidden BOOLEAN NOT NULL DEFAULT FALSE,

    secret_value TEXT NOT NULL,  -- Encrypted AES-256-GCM secret value

    details JSONB NOT NULL,  -- Additional details like created_by, reason for change, etc.

    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,

    PRIMARY KEY (secret_id, version_number)
);


-- TODO: vault_config_files, vault_config_file_versions


-- TODO: Vault Secure Notes
CREATE TABLE vault_secure_notes (
    note_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    project_id BIGINT NOT NULL REFERENCES vault_project(project_id) ON DELETE CASCADE,
    created_by_user_id BIGINT NOT NULL REFERENCES app_user(user_id) ON DELETE CASCADE,

    note_title VARCHAR(100) NOT NULL,
    details JSONB NOT NULL,  -- Additional UI metadata for the secure note

    is_encrypted BOOLEAN NOT NULL DEFAULT TRUE,  -- Indicates if the note content is encrypted
    note_content TEXT NOT NULL,  -- Encrypted or plain text content of the secure note

    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,

    -- Unique note title per user and project combination
    UNIQUE (note_title, created_by_user_id, project_id)
);


-- TODO: Share Vault Secure Notes with other users (Internal sharing)
CREATE TABLE vault_secure_note_internal_shares (
    note_id BIGINT NOT NULL REFERENCES vault_secure_notes(note_id) ON DELETE CASCADE,
    shared_with_user_id BIGINT NOT NULL REFERENCES app_user(user_id) ON DELETE CASCADE,

    -- Use etcd to manage distributed locks for editing permissions
    can_edit BOOLEAN NOT NULL DEFAULT FALSE,  -- Indicates if the shared user can edit the secure note

    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,

    PRIMARY KEY (note_id, shared_with_user_id)
);


-- TODO: Share Vault Secure Notes with public (External sharing) [by link]
CREATE TABLE vault_secure_note_external_shares (
    public_share_id VARCHAR(50) PRIMARY KEY,
    note_id BIGINT NOT NULL REFERENCES vault_secure_notes(note_id) ON DELETE CASCADE,

    password_hash TEXT NULL,    -- Hashed password required to access the public share, if any
    expires_at TIMESTAMPTZ NULL,  -- Expiration time for the public share, if any

    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);


---------------- Approval System (TODO) ----------------


-- TODO: This is not finalized, may need adjustments based on approval workflow requirements
-- Not yet done
-- Approval workflow schema for managing approval requests, associated admins, and chat discussions


CREATE TYPE approval_status_enum AS ENUM (
    'PENDING',
    'APPROVED',
    'REJECTED'
);


CREATE TYPE approval_type_enum AS ENUM (
    'ALL_APPROVALS', -- All admins that are requested for approval should approve
    'ANY_APPROVAL', -- Any one of the requested admins can approve
    'HALF_APPROVAL' -- Half of the requested admins need to approve (If 3 then 2 need to approve; If 4 then 2 need to approve)
);


CREATE TABLE approval_main (
    approval_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    requested_by_user_id BIGINT NOT NULL REFERENCES app_user(user_id) ON DELETE CASCADE,
    organization_id UUID NOT NULL REFERENCES organization(organization_id) ON DELETE CASCADE,

    title VARCHAR(100) NOT NULL,

    approval_type approval_type_enum NOT NULL,  -- Type of approval required (e.g., all, any, half)

    linux_commands TEXT[],  -- List of Linux commands related to the approval request
    approved_servers TEXT[],  -- List of server ID's that have been approved

    approved_till TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expired_at TIMESTAMPTZ NOT NULL,    -- When will the approval request expire

    -- Associated resource tag for the secret key (Only one tag can be associated per secret key)
    resource_tag BIGINT NOT NULL REFERENCES resource_tag(tag_id) ON DELETE CASCADE
);


CREATE TABLE approval_chat (
    chat_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    approval_id BIGINT NOT NULL REFERENCES approval_main(approval_id) ON DELETE CASCADE,
    user_id BIGINT NOT NULL REFERENCES app_user(user_id) ON DELETE CASCADE,

    message TEXT NOT NULL,
    details JSONB,

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);


CREATE TABLE approval_admin (
    approval_id BIGINT NOT NULL REFERENCES approval_main(approval_id) ON DELETE CASCADE,
    admin_user_id BIGINT NOT NULL REFERENCES app_user(user_id) ON DELETE CASCADE,

    approval_status approval_status_enum NOT NULL,
    justification TEXT,  -- Reason or justification for the admin's approval status

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    PRIMARY KEY (approval_id, admin_user_id)
);


CREATE TABLE approval_interaction_users (
    approval_id BIGINT NOT NULL REFERENCES approval_main(approval_id) ON DELETE CASCADE,
    user_id BIGINT NOT NULL REFERENCES app_user(user_id) ON DELETE CASCADE,

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    PRIMARY KEY (approval_id, user_id)
);


---------------- API Keys (TODO) ----------------


-- API keys for an organization
CREATE TABLE api_key (
    api_key_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY, -- Lookup ID for the API key
    organization_id UUID NOT NULL REFERENCES organization(organization_id) ON DELETE CASCADE,

    key_name VARCHAR(100) NOT NULL,
    key_description TEXT NOT NULL,  -- Reason or description for the API key

    -- Example: 'nk-{api_key_id}_base64({actual_api_key_value})' so that its easy to do lookups and verify the key
    key_hash TEXT UNIQUE NOT NULL,  -- HMAC-SHA-256 of the API key value

    -- Only has 'Keys vault' & 'Config files' resource permissions (No other resource management allowed programmatically)
    resource_permissions TEXT[] NOT NULL,  -- Resource-specific permissions for the API key
    -- api:vault:keys:view
    -- api:vault:config:view

    -- Associated resource tag for the API key (Only one tag can be associated per API key)
    resource_tag BIGINT NOT NULL REFERENCES resource_tag(tag_id) ON DELETE CASCADE,

    is_active BOOLEAN DEFAULT TRUE NOT NULL,

    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    expires_at TIMESTAMPTZ,  -- Expiration date for the API key (optional)

    UNIQUE (key_name, organization_id)  -- Unique key name per organization
);


CREATE TABLE api_key_vault_project (
    api_key_id BIGINT NOT NULL REFERENCES api_key(api_key_id) ON DELETE CASCADE,
    vault_project_id BIGINT NOT NULL REFERENCES vault_project(project_id) ON DELETE CASCADE,

    PRIMARY KEY (api_key_id, vault_project_id)  -- Composite primary key to ensure uniqueness
);


---------------- Meet Rooms (TODO) ----------------


CREATE TABLE meeting_room (
    room_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    meeting_code CHAR(12) UNIQUE NOT NULL,  -- Unique meeting code for the room (external people can use this to join)

    created_by_user_id BIGINT NOT NULL REFERENCES app_user(user_id) ON DELETE CASCADE,
    organization_id UUID NOT NULL REFERENCES organization(organization_id) ON DELETE CASCADE,

    room_name VARCHAR(100) NOT NULL,
    room_details JSONB NOT NULL,    -- UI info like Panic call, normal call, description, etc.

    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    expires_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP + INTERVAL '24 hours' NOT NULL -- Max 21 days
);


CREATE TYPE participant_status AS ENUM (
    'JOINED',    -- Participant has joined the meeting room
    'INVITED',    -- Participant has been invited to the meeting room but has not joined yet
    'BANNED'    -- Participant has been banned from the meeting room
);


CREATE TABLE meeting_room_internal_participants (
    room_id BIGINT NOT NULL REFERENCES meeting_room(room_id) ON DELETE CASCADE,
    user_id BIGINT NOT NULL REFERENCES app_user(user_id) ON DELETE CASCADE,

    participant_status participant_status NOT NULL DEFAULT 'INVITED',

    invited_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    last_joined_at TIMESTAMPTZ,

    PRIMARY KEY (room_id, user_id)
);


CREATE TABLE meeting_room_external_participants (
    room_id BIGINT NOT NULL REFERENCES meeting_room(room_id) ON DELETE CASCADE,
    participant_name VARCHAR(255) NOT NULL,

    -- Store the token on the UI, so that they can use it to join the meeting room again
    -- Safe to store the token on the client side as it is used to identify the external participant for rejoining the meeting room
    participant_token CHAR(64) UNIQUE NOT NULL,  -- Token for the external participant to join the meeting room

    waiting_to_join BOOLEAN DEFAULT TRUE NOT NULL,  -- Indicates if the external participant is waiting to join the meeting room

    last_joined_at TIMESTAMPTZ,

    PRIMARY KEY (room_id, participant_name)
);
