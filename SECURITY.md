# Security Policy

## Reporting a vulnerability

Email security reports to **security@rumenx.com**. Please do not open a public GitHub issue for an unpublished vulnerability.

Include what you observed, how to reproduce it, and the version you used. You should receive a first reply within two business days.

## Supported versions

| Version | Supported |
| ------- | --------- |
| 0.1.0-beta.1 | Yes |

## What this crate does

`rumenx-chatbot` stores messages in memory and calls a model the application supplies. It does not send them to a provider. If you implement `Model` with an HTTP client, that client and its API key stay in your application.

The allowance counts messages until `reset`. It is not a substitute for an edge rate limit. The application chooses the client id.

Keep dependencies current with `make audit` and the Dependabot pull requests.
