# A single society over time

[Run the experiment](../README.md#quick-start) · [Implementation status](STATUS.md) · [Architecture](architecture.md)

Socion is the Rust engine responsible for one world, its clock and the history
of each resident. Anthora is a future shared decision model. The experiment
starts with explicit rules so that changes in behavior can be traced back to
changes in state. The stages below describe intended capabilities.

## Approved stages

Start on a local machine with synthetic identities. The first experiment
requires no external AI service, GPU, live account or production server.

| Version | Scope | Where to run it |
| --- | --- | --- |
| v0.1 | 50 virtual people, one persistent world, rule-based choices, memory, timed interactions and a live dashboard | Local simulation with synthetic data |
| v0.2 | More detailed emotions, memories and relationships | Test the adapter against a fake service first, then a local fotove instance with synthetic accounts |
| v0.3 | 1,000 agents and performance tests | Measure CPU, memory and response times locally with both applications running |
| v0.4 | Introduce Anthora and learning from experience | Train locally and test inference with the isolated integration |
| v1.0 | Target 10,000 agents and integrate fotove after isolated testing | Run continuously on the production server at real-time speed after approval |

The [deployment decision (006)](DECISIONS.md)
keeps production independent of the development PC. The population figures
are test targets. Measurements will determine how many residents can run
alongside fotove on the production server.

Use Rust for the engine, PostgreSQL for state and history, React and
TypeScript for the dashboard, WebSocket for live updates and Docker for
the local environment.

Start everyone as strangers with no followers. Give each person a routine,
interests, taste, mood, energy, social preferences, goals and memory.
Use explicit rules and probabilities to decide whether to post, like,
comment, follow, invite, play, vote or take a break. Record what each
agent could see, which choices were available and why it acted or waited.
Relationships and memories can change while the initial rules stay fixed.

## Virtual time and responses

Use the times to test the scheduling rules. Individual routines should
produce varied delays in ordinary runs.

| Virtual time | Example from a profile that requires approval |
| --- | --- |
| 14:20 | Emma sees a photo by Alex. |
| 14:22 | Emma opens his profile. |
| 14:25 | She looks at more photos. |
| 14:28 | She sends a follow request. |
| 17:45 | Alex returns to the platform. |
| 17:48 | He notices the request. |
| 17:50 | He looks at Emma's profile. |
| 17:53 | He accepts. He could also decline or leave the request unanswered for days. |

Some people may visit twenty times a day, others once a week. Simulate
sleep, waking and busy periods. Let daily routines produce quieter nights
where appropriate. Give each person their own response habits.

| Dashboard control | Real time for one virtual day if the engine keeps up |
| --- | --- |
| Pause | Time stands still. |
| 0.5× | 48 hours |
| 1× | 24 hours |
| 10× | 2 hours 24 minutes |
| 100× | 14 minutes 24 seconds |
| 1,000× | 1 minute 26.4 seconds |

Use one clock for every agent, action, deadline and relationship. A person
can see a profile, consider it and send a follow request later. When approval
is required, sending the request leaves it pending. The recipient must
notice it and make a separate decision. They can accept, decline, postpone
or ignore it. Being online, asleep, busy or interested changes the timing.
Two active people can reply quickly. Avoid an automatic chain of replies
at one timestamp or a fixed delay for every person.

For example, Emma sends a request at 22:40. Alex is asleep. He notices
it at 08:10 and accepts at 08:20. That is 9 hours 40 minutes of virtual
time. When the engine keeps up at 100×, it takes 5 minutes 48 seconds
of real time. If Emma withdraws the request first, the scheduled acceptance
cannot create a connection. Check current permissions and deadlines at
execution. The same timing principle applies to likes, comments and rounds.

The planned dashboard will pause, resume, slow down and speed up the same world
while it runs. Use the controls above and measure the highest sustainable speed.
Changing speed affects how quickly the clock advances. Keep pending events
at their original virtual times. While paused, no event or deadline advances.
Save the clock, scheduled work and memories together so a restart preserves
the timeline. Show achieved speed and measure limits on the local PC.

Display the social network, activity, relationships and decision histories.
Compare days 1, 7, 30 and 365 on the same timeline. Observe who becomes
popular, whether groups form and how losing affects participation. Leave
the outcomes open.

## How a decision works

The example below describes v0.4 onward. In v0.1 Socion evaluates the
available choices using rules and probabilities without invoking Anthora.

At 23:47 Emma receives a challenge from Alex. She has lost four rounds
today and is about to go to sleep. The engine knows when the invitation
expires, what Emma can see and which actions she can take.

1. Socion gives Anthora Emma's available choices, current state and relevant
   memories. Alex has his own memories and relationships.
2. Anthora estimates the value of accepting now, waiting or declining.
   Early decisions can explore the options while the model has little data.
3. Socion checks the choice against the rules, carries it out and
   records the outcome. If the invitation expires before Emma replies,
   the engine records the expiry and leaves the round unplayed.
4. A training step can use simulated experiences from many agents to update
   the shared model. Saving Emma's memory and training the model are
   separate operations. The learning algorithm and rewards remain open.

## Purpose and boundaries

Build an independent social simulation engine in Rust. Keep platform-specific
rules and effects in adapters. The first planned adapter is fotove. Test with
a fake platform before connecting any service.

Start with 50 autonomous virtual users, then test 1,000, 5,000 and 10,000.
Keep the system simple, modular and inexpensive to operate. Prioritize
high-quality content, autonomy and zero paid AI API usage. Develop and test
locally before moving to production.

## Agents and decisions

Each virtual user has a distinct personality, interests, activity level,
memory and relationships with other users. Agents share photos, like,
comment, follow, invite others to rounds, accept or decline invitations
and perform other actions supported by the platform.

Start with a small set of actions and add detail where it changes the
choices agents face. Track each agent's routine, energy, mood, goals,
past interactions and relationships. Keep the rules explicit so that
we can tell which behavior the model learned and which the engine imposed.

## Interaction modes and safeguards

Each mode must have its own independent on/off switch.

| Mode | Initiator and behavior |
| --- | --- |
| Virtual-to-Virtual | Virtual users interact with one another. |
| Virtual-to-Human | A virtual user initiates contact with a consenting person, for example by inviting them to a round, liking or commenting on their post, or following them. |
| Human-to-Virtual | A person initiates an interaction with a virtual user, who can respond. |

Clearly label virtual accounts. Require consent from real users for
interactions involving them. Keep synthetic activity separate from real
statistics and competition results.

## Scheduling and content reserves

Schedule posts, likes, comments, invitation responses and other interactions
at different times according to each agent's personality, activity level and
current state. Persist scheduled work so it survives server restarts.

Keep prepared content in reserve and use it gradually. Uploading a new batch
must not trigger immediate activity across the entire population. Alert the
operator when reserves run low.

## Data growth and retention

These workload estimates assume 20 interactions per user per day,
one photo per user per week and 500 KB per photo on average. Monthly figures
use 30 days. Annual interaction figures use 12 such months, while annual
photo storage uses 52 weeks. Storage excludes the database, thumbnails,
indexes and backups.

| Metric | 1,000 users | 5,000 users | 10,000 users |
| --- | ---: | ---: | ---: |
| Interactions per day | 20,000 | 100,000 | 200,000 |
| Interactions per month | 600,000 | 3 million | 6 million |
| Interactions per year | 7.2 million | 36 million | 72 million |
| New photos per month | 4,286 | 21,429 | 42,857 |
| Photo storage per year | 26 GB | 130 GB | 260 GB |

Preserve old posts, interactions and user histories. Aim to keep CPU, RAM
and server costs from growing in direct proportion to accumulated data.
Evaluate object storage, WebP compression, archiving, memory management,
database optimization and log retention.
