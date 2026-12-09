# N-Ops TURN Server --- Deployment & Recovery Notes

**Server:** Debian 13, 2 vCPU, 4 GB RAM\
**TURN hostname:** `<YOUR-DOMAIN-NAME>`\
**Public IPv4 observed during setup:** `<YOUR-IP>`\
**Software:** coturn + Let's Encrypt (Certbot)\
**Purpose:** WebRTC audio, video, and screen-sharing connectivity

> These notes document the deployment steps and troubleshooting
> encountered. Keep secrets out of this file. Values such as the TURN
> shared secret and generated TURN credentials must be stored in a
> password manager or secret manager, not committed to Git.

------------------------------------------------------------------------

## 1. Current deployment status

Based on the tests reported during setup:

  -----------------------------------------------------------------------
  Item                                Status
  ----------------------------------- -----------------------------------
  DNS `<YOUR-DOMAIN-NAME>` resolves to     Passed during setup
  server IPv4                         

  Public IPv4 matched DNS result      Passed

  Let's Encrypt certificate issued    Passed

  coturn service starts               Passed

  TURN authentication using REST      Passed
  credentials                         

  UDP relay on port 3478              Passed

  TCP relay on port 3478              Passed

  TLS relay on port 5349              Reported fixed; retain a repeatable
                                      test below

  Automatic certificate renewal and   Hook configured; dry-run renewal
  coturn reload                       should be verified

  N-Ops Rust credential endpoint      Not implemented in this setup

  N-Ops frontend integration          Not implemented in this setup

  Real audio/video/screen-sharing     Not yet confirmed
  call                                
  -----------------------------------------------------------------------

The browser Trickle ICE screenshot showed successful `relay` candidates
for UDP and TCP, with relay addresses on `<YOUR-IP>` and relay
ports inside `49160–49999`. TLS initially failed because coturn could
not read the private key and nothing was listening on TCP 5349. The
certificate-copy approach below was used to address that.

------------------------------------------------------------------------

## 2. Network and DNS prerequisites

Create a DNS record:

  Type   Name     Value
  ------ -------- ------------------
  A      `turn`   `<YOUR-IP>`

If an AAAA record exists, it must point to a correctly configured IPv6
address on this server. Otherwise remove the stale AAAA record; an
incorrect IPv6 record can cause clients to try an unreachable address.

Check DNS and public IPv4:

``` bash
dig +short A <YOUR-DOMAIN-NAME>
dig +short AAAA <YOUR-DOMAIN-NAME>
curl -4 https://api.ipify.org
echo
```

The A record and `curl -4` result should match. During this deployment
the observed IPv4 was `<YOUR-IP>`.

If the VPS provider has a cloud firewall/security group, configure it as
well as UFW. Both layers must permit the required inbound traffic.

### Required inbound ports

  Port           Protocol   Purpose
  -------------- ---------- ---------------------------------------------------------
  22             TCP        SSH administration; restrict source IP where practical
  80             TCP        Let's Encrypt HTTP-01 validation and standalone renewal
  3478           UDP        TURN over UDP and STUN
  3478           TCP        TURN over TCP
  5349           TCP        TURN over TLS
  49160--49999   UDP        TURN media relay allocation range
  49160--49999   TCP        TURN relay TCP allocations, if enabled/needed

UFW commands used:

``` bash
ufw allow 80/tcp
ufw allow 3478/udp
ufw allow 3478/tcp
ufw allow 5349/tcp
ufw allow 49160:49999/udp
ufw allow 49160:49999/tcp
ufw status numbered
```

An earlier narrower range `49160:49200` was also opened. It is redundant
once the wider range is open; remove the narrow duplicate rules if
desired after confirming rule numbers with `ufw status numbered`. Do not
delete rules by number without checking because UFW renumbers them.

Keep port 80 open if continuing to use Certbot standalone HTTP-01
renewal. Alternatively, migrate to a DNS-01 challenge before closing it.

------------------------------------------------------------------------

## 3. Install coturn and enable the service

``` bash
apt update
apt install -y coturn openssl ufw curl dnsutils
```

Enable coturn in Debian's defaults file:

``` bash
sed -i 's/^#\?TURNSERVER_ENABLED=.*/TURNSERVER_ENABLED=1/' /etc/default/coturn
cat /etc/default/coturn
```

Expected:

``` ini
TURNSERVER_ENABLED=1
```

Back up the configuration before editing:

``` bash
cp -a /etc/turnserver.conf /etc/turnserver.conf.backup
```

------------------------------------------------------------------------

## 4. Generate and protect the TURN shared secret

Generate a fresh secret:

``` bash
openssl rand -hex 32
```

Use the newly generated value as `static-auth-secret` in
`/etc/turnserver.conf`.

**Security requirements:**

-   Do not reuse a secret that has been pasted into chat, logs, tickets,
    source control, or another untrusted location.
-   A shared secret was exposed during the original setup conversation.
    It must not be reused.
-   Never put the shared secret in browser JavaScript, a mobile app
    bundle, a public repository, or an API response.
-   Store it in a backend secret manager or a root-readable
    environment/configuration secret.
-   If it is exposed, rotate it in coturn and the backend together.

------------------------------------------------------------------------

## 5. coturn configuration

Edit:

``` bash
nano /etc/turnserver.conf
```

Use this as a baseline, replacing the placeholder with the new private
secret. Review the settings against the installed coturn version and
your actual server/network before production use.

``` ini
# N-Ops TURN server
server-name=<YOUR-DOMAIN-NAME>
realm=<YOUR-DOMAIN-NAME>

# Listener ports
listening-port=3478
tls-listening-port=5349

# TURN REST authentication
fingerprint
use-auth-secret
static-auth-secret=REPLACE_WITH_NEW_PRIVATE_64_HEX_CHARACTER_SECRET
stale-nonce=600

# TLS certificate paths (protected copies; see section 6)
cert=/etc/coturn/tls/fullchain.pem
pkey=/etc/coturn/tls/privkey.pem

# Relay allocation range
min-port=49160
max-port=49999

# Peer protections
no-loopback-peers
no-multicast-peers

# Initial allocation quotas; tune from observed load
total-quota=100
user-quota=8

# Initial bandwidth settings; tune after measuring real traffic
max-bps=1500000
bps-capacity=10000000

# Disable administrative CLI
no-cli

# Logging
simple-log
```

Important:

-   Do not add `no-udp`; normal WebRTC connectivity needs UDP.
-   Do not add `no-tls`; TLS is required for the `turns:` endpoint.
-   Do not add `lt-cred-mech` to this REST-auth configuration.
-   Do not configure `external-ip` unless the server is actually behind
    NAT or has a different private/public address mapping. The public
    IPv4 observed in this deployment matched DNS.
-   `total-quota`, `user-quota`, `max-bps`, and `bps-capacity` are
    initial limits, not guaranteed concurrency figures. Load-test and
    tune them.
-   A TURN relay is not an SFU. coturn relays packets; it does not mix
    or distribute group media like a media server.

------------------------------------------------------------------------

## 6. Certificate issuance and the TLS permission issue

### 6.1 Issue the certificate

The first Certbot attempt failed because Let's Encrypt could not connect
to TCP port 80. UFW did not initially allow port 80. After opening TCP
80 and confirming the public IPv4 matched DNS, this succeeded:

``` bash
certbot certonly --standalone --preferred-challenges http -d <YOUR-DOMAIN-NAME>
```

Certificate paths:

``` text
/etc/letsencrypt/live/<YOUR-DOMAIN-NAME>/fullchain.pem
/etc/letsencrypt/live/<YOUR-DOMAIN-NAME>/privkey.pem
```

Inspect certificate:

``` bash
openssl x509 \
  -in /etc/letsencrypt/live/<YOUR-DOMAIN-NAME>/fullchain.pem \
  -noout -subject -issuer -dates
```

The certificate issued during setup had subject `CN=<YOUR-DOMAIN-NAME>` and
expiry `2027-03-09`. Always check the current dates rather than relying
on this historical value.

### 6.2 Why TLS initially failed

The following checks showed the cause:

``` text
sudo -u turnserver test -r .../privkey.pem  -> FAILED
ss -lntp | grep 5349                        -> no listener
openssl s_client ...:5349                   -> connection refused
```

The certificate existed, but the `turnserver` account could not read the
private key. coturn therefore did not open the TLS listener.

### 6.3 Protected certificate copies

Instead of making the Let's Encrypt private key world-readable, create a
dedicated directory readable only by root and the coturn service group:

``` bash
install -d -o root -g turnserver -m 0750 /etc/coturn/tls

install -o root -g turnserver -m 0640 \
  /etc/letsencrypt/live/<YOUR-DOMAIN-NAME>/fullchain.pem \
  /etc/coturn/tls/fullchain.pem

install -o root -g turnserver -m 0640 \
  /etc/letsencrypt/live/<YOUR-DOMAIN-NAME>/privkey.pem \
  /etc/coturn/tls/privkey.pem
```

Verify:

``` bash
ls -la /etc/coturn/tls/

sudo -u turnserver test -r /etc/coturn/tls/fullchain.pem \
  && echo "Certificate readable: PASS" || echo "Certificate readable: FAIL"

sudo -u turnserver test -r /etc/coturn/tls/privkey.pem \
  && echo "Private key readable: PASS" || echo "Private key readable: FAIL"
```

The expected owner/group/modes are root:turnserver and `0640` for the
files, with root:turnserver and `0750` for the directory.

Set the coturn paths in `/etc/turnserver.conf`:

``` ini
cert=/etc/coturn/tls/fullchain.pem
pkey=/etc/coturn/tls/privkey.pem
```

Ensure `tls-listening-port=5349` is present and there is no active
`no-tls` directive.

### 6.4 Automatic certificate deployment hook

Create the hook:

``` bash
mkdir -p /etc/letsencrypt/renewal-hooks/deploy

cat > /etc/letsencrypt/renewal-hooks/deploy/coturn.sh <<'EOF'
#!/bin/sh
set -eu

install -d -o root -g turnserver -m 0750 /etc/coturn/tls

install -o root -g turnserver -m 0640 \
  "$RENEWED_LINEAGE/fullchain.pem" \
  /etc/coturn/tls/fullchain.pem

install -o root -g turnserver -m 0640 \
  "$RENEWED_LINEAGE/privkey.pem" \
  /etc/coturn/tls/privkey.pem

systemctl restart coturn
EOF

chmod 750 /etc/letsencrypt/renewal-hooks/deploy/coturn.sh
```

Test the renewal configuration:

``` bash
certbot renew --dry-run
```

A dry run tests the renewal flow; it does not replace the live
production certificate. Confirm that the deployment hook is executed in
the test environment as expected. Do not assume renewal is complete
until the dry run succeeds and the hook behavior has been verified.

------------------------------------------------------------------------

## 7. Start and inspect coturn

``` bash
systemctl enable coturn
systemctl restart coturn
systemctl status coturn --no-pager
```

Check listeners:

``` bash
ss -lntup | grep -E '3478|5349'
```

Expected listener types:

-   UDP 3478
-   TCP 3478
-   TCP 5349

Check logs:

``` bash
journalctl -u coturn -n 80 --no-pager
journalctl -u coturn -f
```

Use `Ctrl+C` to stop following logs.

------------------------------------------------------------------------

## 8. Generate temporary test credentials

coturn REST authentication uses a timestamp-based username and an
HMAC-SHA1 password, Base64-encoded.

The username format used here is:

``` text
EXPIRATION_UNIX_TIMESTAMP:user-id
```

The password is:

``` text
Base64(HMAC-SHA1(shared_secret, username))
```

Generate a short-lived test credential on the server. This script
prompts for the secret without echoing it:

``` bash
python3 - <<'PY'
import time
import hmac
import hashlib
import base64
import getpass

secret = getpass.getpass("Enter the NEW coturn shared secret: ")
if not secret:
    raise SystemExit("Secret cannot be empty")

username = f"{int(time.time()) + 600}:test-user"
password = base64.b64encode(
    hmac.new(secret.encode(), username.encode(), hashlib.sha1).digest()
).decode()

print("\nTemporary TURN test credentials (valid for 10 minutes):")
print("Username:", username)
print("Password:", password)
PY
```

Do not save these test credentials in a public file or source
repository. Generate fresh credentials after expiry.

------------------------------------------------------------------------

## 9. Browser test with WebRTC Trickle ICE

Open:

https://webrtc.github.io/samples/src/content/peerconnection/trickle-ice/

For each test, add one server entry with the URI, username, and
password. Select ICE transport policy `relay`, then click **Gather
candidates**.

Test these separately:

  Test       URI
  ---------- ------------------------------------------
  STUN       `stun:<YOUR-DOMAIN-NAME>:3478`
  TURN UDP   `turn:<YOUR-DOMAIN-NAME>:3478?transport=udp`
  TURN TCP   `turn:<YOUR-DOMAIN-NAME>:3478?transport=tcp`
  TURN TLS   `turns:<YOUR-DOMAIN-NAME>:5349?transport=tcp`

For TURN tests, enter the temporary username and password. STUN does not
use TURN credentials.

### Interpret the results

-   A candidate with type `relay` means the browser obtained a TURN
    relay candidate.
-   A `srflx` candidate is a server-reflexive candidate, typically from
    STUN; it does not prove TURN relay allocation.
-   In the Trickle ICE results, `Protocol` describes the candidate
    transport, while `relayProtocol` indicates the protocol used between
    the browser and TURN server.
-   For TURN over TLS, expect a relay candidate and `relayProtocol`
    `tcp`.
-   Candidate gathering alone does not prove end-to-end media works.
    Test a real call between clients on different networks.

During testing, watch server logs:

``` bash
journalctl -u coturn -f
```

### What happened during the original test

The browser initially showed:

-   UDP relay candidate: successful.
-   TCP relay candidate: successful.
-   TLS relay: failed to establish connection.

The server diagnostics then identified:

-   Private key unreadable by `turnserver`.
-   No TCP listener on port 5349.
-   Local TLS handshake refused the connection.

The protected certificate-copy solution was applied. TLS was
subsequently reported as working. Re-run the TLS test from this section
whenever validating the server.

------------------------------------------------------------------------

## 10. Repeatable server health check

Run this block after changes or when troubleshooting:

``` bash
echo "===== DNS ====="
dig +short A <YOUR-DOMAIN-NAME>
dig +short AAAA <YOUR-DOMAIN-NAME>

echo "===== PUBLIC IPv4 ====="
curl -4 -s https://api.ipify.org
echo

echo "===== SERVICE ====="
systemctl is-active coturn
systemctl status coturn --no-pager

echo "===== LISTENERS ====="
ss -lntup | grep -E '3478|5349' || true

echo "===== TLS FILE PERMISSIONS ====="
ls -ld /etc/coturn /etc/coturn/tls
ls -l /etc/coturn/tls
sudo -u turnserver test -r /etc/coturn/tls/fullchain.pem && echo "certificate readable: PASS" || echo "certificate readable: FAIL"
sudo -u turnserver test -r /etc/coturn/tls/privkey.pem && echo "private key readable: PASS" || echo "private key readable: FAIL"

echo "===== CERTIFICATE DATES ====="
openssl x509 -in /etc/coturn/tls/fullchain.pem -noout -subject -issuer -dates

echo "===== LOCAL TLS HANDSHAKE ====="
timeout 8 openssl s_client \
  -connect 127.0.0.1:5349 \
  -servername <YOUR-DOMAIN-NAME> </dev/null 2>&1 | tail -20

echo "===== FIREWALL ====="
ufw status verbose

echo "===== RECENT LOGS ====="
journalctl -u coturn -n 50 --no-pager
```

Do not paste configuration files or diagnostic output that contains the
`static-auth-secret`.

------------------------------------------------------------------------

## 11. Troubleshooting guide

### Certbot reports timeout connecting to port 80

1.  Check DNS A record:

    ``` bash
    dig +short A <YOUR-DOMAIN-NAME>
    ```

2.  Check server public IPv4:

    ``` bash
    curl -4 https://api.ipify.org
    ```

3.  Allow TCP 80 in UFW:

    ``` bash
    ufw allow 80/tcp
    ```

4.  Allow TCP 80 in the VPS provider firewall.

5.  Ensure no other service conflicts with Certbot standalone.

6.  Retry:

    ``` bash
    certbot certonly --standalone --preferred-challenges http -d <YOUR-DOMAIN-NAME>
    ```

### TURN browser test says empty username or password

The Trickle ICE page requires username and password for TURN entries.
Generate timestamp-based REST credentials using section 8. Do not leave
either field blank.

### UDP/TCP relay works but TLS fails

Check, in this order:

``` bash
sudo -u turnserver test -r /etc/coturn/tls/privkey.pem && echo PASS || echo FAIL
ss -lntp | grep 5349
journalctl -u coturn -n 80 --no-pager
openssl s_client -connect 127.0.0.1:5349 -servername <YOUR-DOMAIN-NAME> </dev/null
```

Also check:

-   `tls-listening-port=5349` exists.
-   No active `no-tls` directive.
-   Certificate and private key paths in `/etc/turnserver.conf` are
    correct.
-   Provider firewall and UFW permit TCP 5349.
-   The certificate and private key are a matching pair.

### coturn cannot read the private key

Use the protected copy method in section 6.3. Do not use `chmod 777` and
do not make the Let's Encrypt private key world-readable.

### Relay allocation fails

Check:

-   The timestamp in the username has not expired.
-   The username and password were generated from the same current
    shared secret configured in coturn.
-   The HMAC input is the exact username string.
-   The browser is using the correct TURN URI and credentials.
-   Relay ports `49160–49999` are open in both UFW and the provider
    firewall.
-   coturn logs for authentication, allocation, or peer-address errors.

### Service starts but no listener appears

``` bash
systemctl status coturn --no-pager
journalctl -u coturn -n 100 --no-pager
grep -nE '^(no-tls|tls-listening-port|cert=|pkey=|listening-port|no-udp|no-tcp)' /etc/turnserver.conf
```

Inspect errors before changing configuration. Avoid blindly adding
options.

------------------------------------------------------------------------

## 12. N-Ops backend integration --- next phase

This phase was not completed as part of the server setup.

The intended flow:

1.  User authenticates with N-Ops.
2.  User joins or creates a call.
3.  Rust backend verifies the user's permission to access that call.
4.  Backend generates short-lived TURN REST credentials using the shared
    secret.
5.  Backend returns ICE server configuration to the authorized client.
6.  Client creates its `RTCPeerConnection` with those ICE servers.
7.  WebRTC uses direct connectivity when possible and TURN relay when
    necessary.

Suggested endpoint:

``` http
GET /api/v1/calls/turn-credentials
```

The endpoint must require normal N-Ops authentication and should verify
call membership/authorization if credentials are scoped to a call.

Example response shape (illustrative only):

``` json
{
  "iceServers": [
    {
      "urls": ["stun:<YOUR-DOMAIN-NAME>:3478"]
    },
    {
      "urls": [
        "turn:<YOUR-DOMAIN-NAME>:3478?transport=udp",
        "turn:<YOUR-DOMAIN-NAME>:3478?transport=tcp",
        "turns:<YOUR-DOMAIN-NAME>:5349?transport=tcp"
      ],
      "username": "EXPIRATION:user-id",
      "credential": "GENERATED_HMAC_PASSWORD"
    }
  ],
  "expiresIn": 600
}
```

Backend implementation requirements:

-   Keep the shared secret exclusively on the server.
-   Generate username as
    `<expiration-unix-seconds>:<stable-user-or-session-id>`.
-   Generate credential as Base64-encoded HMAC-SHA1 over the exact
    username, keyed by the shared secret.
-   Use a short expiry, such as 10 minutes, and refresh credentials for
    long-running calls when needed.
-   Do not log the secret or generated password.
-   Apply rate limiting and authorization checks.
-   Do not treat possession of TURN credentials as authorization to join
    a call; call membership must be enforced by the
    signaling/application backend.
-   Store the secret in a secret manager or protected server
    configuration, not in source code.
-   Add tests that compare generated credentials with a known test
    vector and verify expiry formatting.

Frontend example:

``` typescript
const response = await fetch("/api/v1/calls/turn-credentials", {
  credentials: "include"
});

if (!response.ok) {
  throw new Error("Unable to obtain TURN credentials");
}

const { iceServers } = await response.json();

const peerConnection = new RTCPeerConnection({
  iceServers,
  iceTransportPolicy: "all",
  bundlePolicy: "max-bundle"
});
```

Use the actual N-Ops authentication mechanism and API client rather than
copying this illustrative fetch call blindly.

------------------------------------------------------------------------

## 13. WebRTC signaling and media architecture

coturn does not replace signaling. N-Ops still needs to exchange:

-   SDP offer and answer.
-   ICE candidates.
-   Call creation/join/leave events.
-   Participant and permission state.
-   Media track state and renegotiation events.

For 1-to-1 calls, peer-to-peer WebRTC with coturn fallback is a
reasonable architecture.

For group calls, consider an SFU such as LiveKit, mediasoup, or Janus.
coturn is a relay service, not an SFU; it does not mix or selectively
forward group media.

Screen sharing generally uses a WebRTC media track. The signaling and
call permission model must authorize who can start/stop sharing and who
can receive the stream.

------------------------------------------------------------------------

## 14. Production readiness checklist

### TURN infrastructure

-   [ ] DNS A record points to the correct public IPv4.
-   [ ] Any AAAA record points to working IPv6 or has been removed.
-   [ ] Provider firewall permits required ports.
-   [ ] UFW permits required ports.
-   [ ] New private TURN shared secret is in use.
-   [ ] No shared secret is present in source control or frontend
    assets.
-   [ ] coturn starts automatically.
-   [ ] UDP relay test returns a `relay` candidate.
-   [ ] TCP relay test returns a `relay` candidate.
-   [ ] TLS relay test returns a `relay` candidate.
-   [ ] Certificate renewal dry run succeeds.
-   [ ] Renewal hook updates protected certificate copies and restarts
    coturn.
-   [ ] Service logs and resource usage are monitored.
-   [ ] Bandwidth and concurrency limits have been load-tested.

### N-Ops application integration

-   [ ] Rust credential endpoint implemented.
-   [ ] Endpoint requires authenticated users.
-   [ ] Call membership/authorization checked.
-   [ ] Credentials are short-lived.
-   [ ] Shared secret never reaches clients.
-   [ ] Frontend fetches ICE configuration dynamically.
-   [ ] Credentials can be refreshed for long-running calls.
-   [ ] WebSocket/signaling exchanges SDP and ICE candidates securely.
-   [ ] Real audio call tested across different networks.
-   [ ] Real video call tested across different networks.
-   [ ] Screen sharing tested.
-   [ ] Group-call architecture decision made; SFU added if needed.

------------------------------------------------------------------------

## 15. Useful references

-   coturn project: https://github.com/coturn/coturn
-   coturn example configuration:
    https://github.com/coturn/coturn/blob/master/examples/etc/turnserver.conf
-   WebRTC Trickle ICE test:
    https://webrtc.github.io/samples/src/content/peerconnection/trickle-ice/
-   MDN RTCPeerConnection:
    https://developer.mozilla.org/en-US/docs/Web/API/RTCPeerConnection
-   Let's Encrypt Certbot instructions: https://certbot.eff.org/

------------------------------------------------------------------------

**Operational reminder:** This document intentionally does not contain
the TURN shared secret, generated test password, SSH credentials, or any
other private credential. Keep those in a password manager or secret
manager.
