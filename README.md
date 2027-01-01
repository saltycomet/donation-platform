# Donation Platform

An all-or-nothing crowdfunding program on Solana. Anyone can create a campaign with a goal and a deadline, and others can donate SOL until the deadline. If the goal is reached, the author claims the funds. If not, donors can get their money back.

## Stack
Rust, Anchor, LiteSVM

## Instructions
| Instruction | Who can call | When | Purpose |
| --- | --- | --- | --- |
| `start` | anyone | any time | creates a campaign |
| `donate` | anyone | before the deadline | sends SOL to a campaign |
| `claim` | author | after the deadline, goal reached, once | sends the funds to the author |
| `refund` | donor | after the deadline, goal not reached | returns the donor's SOL |

## Accounts
| Account | Seeds | Fields |
| --- | --- | --- |
| `Campaign` | `["donation-app", author, campaign_id]` | `author`, `campaign_id`, `goal`, `raised`, `deadline`, `claimed`, `bump` |
| `Donation` | `["donation", campaign, sender]` | `sender`, `campaign`, `amount`, `bump` |

## Build and test
```bash
anchor build
anchor test
```