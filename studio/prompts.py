"""What the workers are told. How to do it well is in the skills; here is only what to do."""

INTERVIEW = """Somebody wants a retro game. Load the skill `game-interview` and talk with them.
Your answer is shown to them as it is.

Their wish, as they typed it:
<wish>
{text}
</wish>"""

DESIGN = """The person is content with design/brief.md. Load the skill `game-design`, and write the
whole design into design/: README.md, gameplay.md, world.md, presentation.md and production.md.
Do not write reviews.md yet. End with three sentences for the person about the game that it has
become."""

REVIEW = """You are reviewer {letter}. Load the skill `design-review`, review the design in design/,
and write your findings into design/{file}. Do not read the findings of others."""

REVISE = """Two reviewers have read your design: design/review_rules.md (R) and
design/review_play.md (P). Go through them as the skill `game-design` says under "Revising":
check each finding, mend the pages, and write design/reviews.md. End with three sentences for the
person about what has changed."""

COMMENT = """The person has read the design and says:
<comment>
{text}
</comment>
Change the design accordingly, in all places that it touches, and add it to design/reviews.md. End
with three sentences for the person about what has changed."""

PLAN = """Load the skill `game-plan`. Read all of design/ but the two review files, and
write plan/tasks.json, with at most {most} tasks."""

TASK = """Your task in this game is `{id}`: {title}

{goal}

It is done when:
{done}

You own these files, and may change no others: {files}
You may also write scripts of buttons of your own, play/try_NAME.keys{tests}.

The design is in design/; read README.md there first and then what concerns you, but not the
reviews. Load your skills. Work in small steps, and check after each. What others have made is in the project already, and what is still missing others make
right now."""

TESTS = (", and change play/smoke.keys to show what is new, and tests of others in tests/ "
         "where your task makes what they expect wrong. Never weaken a test to get past it")

MEND = """The studio has checked your work, and it is not finished:

{problems}

Mend that, check it yourself, and look at the pictures again."""

TAKE_OVER = """

Somebody else has begun this, and you go on. What they did is in the files: look at it before you
change anything."""

NOTHING = "You have not changed any of your files."

FORM = """This is not finished yet:

{problems}

Mend that."""

PLAYTEST = """Load the skills `game-playtest`, `rivet-test` and `game-plan`. Play the game, and write
design/playtest.md and plan/fixes.json. This is playtest {number} of at most {most}."""
