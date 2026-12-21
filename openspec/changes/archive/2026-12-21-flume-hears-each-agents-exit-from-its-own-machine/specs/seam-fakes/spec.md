# Spec Delta

## ADDED Requirements

### Requirement: The fake terminal sends each watched agent's exit

The fake terminal SHALL arm a watch on each identity it is asked, logging each arm, and hear an agent's exit when its program ends by a test's kill, its close or a scheduled stop, calling the watch's wake then. A test SHALL be able to hold an exit back and send it later, script a watch with no sender yet, and put a watch's sender out of reach and bring it back. An agent brought back bare SHALL be another run, so a watch hears the start's run gone (`a-fake-is-proved-by-its-seams-suite-alone`).

#### Scenario: Each way an exit is heard

- **WHEN** the test `the_fake_terminal_sends_each_watched_exit` arms watches on agents it then kills, closes, schedules stopped, holds back and sends, scripts with no sender, puts out of reach and brings back, and brings back bare
- **THEN** each watch answers as scripted, each wake is called once at the exit or the loss, a held exit is heard only when sent, and the watch armed after the bare bring-back answers gone

#### Scenario: The seam's scenarios

- **WHEN** the terminal seam's scenarios run against the fake terminal in `the_fake_terminal_passes_the_terminal_scenarios`
- **THEN** the watch's scenarios pass with the others

## MODIFIED Requirements

### Requirement: The fake agent's parts follow its scripts

The fake agent SHALL build each part its scripts give it and degrade each other. Started, instructions, received, asking, own work, last words, send-back, guard, on-quiet and windows SHALL be built unless a script degrades them, spent always, and deliver, the mode, carry and own settings once scripted. Each part it degrades SHALL then be answered the lesser way. It SHALL pass the agent seam's parts scenarios under each of its harnesses (`a-fake-is-proved-by-its-seams-suite-alone`).

#### Scenario: The fake scripted as each harness scripts it

- **WHEN** the agent seam's scenarios run against the fake agent scripted as its harness does by default, then to carry none, take no own settings, report no windows, offer no hooks, pass no instructions, start through the launcher, read asking alone from its terminal, and read the four from its terminal
- **THEN** its parts build every part by default, and each script degrades its own parts alone: carry; own settings; windows; send-back, guard and on-quiet together; instructions; started; asking alone; and received, asking, own work and last words together

#### Scenario: The fake as a new fake makes it

- **WHEN** the test `a_new_fake_agent_builds_its_default_parts` asks a fake agent that no test has scripted for its parts
- **THEN** started, instructions, received, asking, own work, last words, send-back, guard, on-quiet, windows and spent are built, and deliver, the mode, carry and own settings are degraded
