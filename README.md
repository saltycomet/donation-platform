# Donation platform
Donation platform based on Sol. One wallet create donate campaign with deadline, other can donate sols into it until deadline. If campaign wasn't raised - donars could refund ther donations. Author of campaign only can claim it once, after deadline.

## Stack
Rust, anchor, LiteSVM

## Instructions
| instruction | who can call | purpose |
| --- | --- | --- |
| start | anyone | start donate compaign |
| donation | anyone | send sols into campaign |
| refund | sender | refund sols from campaign |
| claim | author | take sols from compaign |

## Accounts
| account | seed | fields |
| --- | --- | --- |
| Campaign | [b"donation-app", campaign.author, campaign.id] | id, goal, raised, deadline, author, claimed, bump |
| Donation | [b"donation", campaign.key, sender.key] | sender, campaign, amount, bump |

## Launch
``` bash
anchor build
anchor test
```