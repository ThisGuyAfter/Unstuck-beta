//! Plans for any task, matched on what kind of action it is. `{x}` is the rest
//! of the person's own sentence, `{t}` the whole task. Not AI.

use crate::playbooks::{p, Playbook};

macro_rules! book {
    ($name:literal, [$($v:literal),*], [$($n:literal),*], [$($ph:expr),* $(,)?]) => {
        Playbook { name: $name, verbs: &[$($v),*], objects: &[$($n),*], phases: &[$($ph),*] }
    };
}

/// `verbs` must start the task; `objects` are nouns that identify it anywhere.
pub(crate) const EVERYDAY: &[Playbook] = &[
    book!("appointment", ["schedule", "book", "reschedule", "make an appointment"], ["appointment", "dentist", "doctor", "haircut"], [
        p("Prepare", "Find the number or booking page for {x} and check two times you are free.", 4, &["Search your contacts or the web for {x}.", "Open your calendar.", "Note two times that work."]),
        p("Book", "Call or book online. Ask for the first time that fits.", 7, &["Press call, or open the booking page.", "Say: I'd like to book a time.", "Pick the first one that fits."]),
        p("Save it", "Put it in your calendar with an alert.", 2, &["Add the date and time.", "Turn on an alert the day before."]),
    ]),
    book!("shopping", ["buy", "get", "order", "shop for", "pick up"], ["groceries", "shopping"], [
        p("Decide", "Write exactly what you need for {t}, and a price limit.", 4, &["Write the first thing you need.", "Add anything else.", "Pick the most you want to spend."]),
        p("Get it", "Order it online, or go to one shop that has it.", 15, &["Open one shop or app.", "Search for the first thing.", "Add it and check out."]),
        p("Finish", "Put it where it will be used and note any delivery date.", 3, &["Put it away, or note when it arrives."]),
    ]),
    book!("message", ["text", "message", "dm", "tell", "ask", "reply", "email", "respond", "answer"], ["message"], [
        p("Open", "Open the conversation for: {t}.", 1, &["Open the app.", "Find the person."]),
        p("Write", "Write two plain sentences. It does not need to be perfect.", 4, &["Type hello.", "Type the one thing you need to say.", "Add a question if you need an answer."]),
        p("Send", "Read it once and send.", 1, &["Read it once.", "Press send."]),
    ]),
    book!("writing", ["write", "draft", "type up"], ["essay", "report", "resume", "cv", "letter", "assignment"], [
        p("Set up", "Open a blank page and put the title at the top: {x}.", 2, &["Open a document.", "Type the title."]),
        p("Rough draft", "List three points, badly is fine.", 6, &["Type one point.", "Type a second.", "Type a third."]),
        p("Rough draft", "Write a few sentences under the easiest point first.", 15, &["Pick the easiest point.", "Write one sentence.", "Write two more.", "Move to the next point."]),
        p("Finish", "Read it once, fix the obvious, and save or send.", 7, &["Read it once.", "Fix obvious mistakes.", "Save or send."]),
    ]),
    book!("study", ["study", "read", "learn", "revise", "review", "practice", "practise"], ["homework", "exam", "test"], [
        p("Set up", "Open the material for {x} and put your phone out of reach.", 3, &["Get the book or file.", "Open to where you stopped.", "Put your phone across the room."]),
        p("Work", "Do one small section: one page or one question.", 15, &["Read one paragraph or question.", "Write one line about it.", "Do the next one."]),
        p("Close", "Mark where you stopped and what is next.", 2, &["Bookmark the spot.", "Write the next page or question."]),
    ]),
    book!("fixing", ["fix", "repair", "replace", "install", "change", "set up", "assemble", "build"], [], [
        p("Look", "Go to {x} and note what is wrong or what is in the box.", 4, &["Walk over to it.", "Look at it, or take a photo.", "Say what is wrong in a few words."]),
        p("Gather", "Find the instructions and the tools or parts for this one job.", 8, &["Search for the manual or a short video.", "Note the tools shown.", "Bring them over."]),
        p("Do it", "Follow one instruction at a time. Stop if anything involves mains power, gas or plumbing you are unsure of.", 20, &["Do the first instruction.", "Do the next.", "If stuck or unsafe, stop and note who to ask."]),
        p("Check", "Test it and put the tools away.", 5, &["Try it.", "Put tools away."]),
    ]),
    book!("cleaning", ["clean", "wash", "vacuum", "hoover", "mop", "scrub", "wipe", "dust", "sweep", "tidy"], [], [
        p("Clear", "Move loose things off or away from {x}.", 4, &["Pick up one thing near {x}.", "Move the rest."]),
        p("Clean", "Get the one tool it needs and clean {x}, one section at a time.", 12, &["Get a cloth, brush or vacuum.", "Clean one section.", "Do the next section."]),
        p("Finish", "Put the tool away and return anything that belongs.", 3, &["Put the tool away.", "Put things back."]),
    ]),
    book!("sorting", ["organize", "organise", "sort", "declutter", "clear"], [], [
        p("Start small", "Pick one section of {x}. Just one.", 2, &["Look at {x}.", "Point to one corner or group."]),
        p("Sort", "Make three groups: keep, move elsewhere, get rid of.", 12, &["Pick up one item.", "Put it in keep, move or go.", "Repeat for that section."]),
        p("Finish", "Return the keepers and take the other two groups out.", 6, &["Put keepers back.", "Bag what is going.", "Move the rest to where it lives."]),
    ]),
    book!("cooking", ["cook", "make dinner", "make lunch", "make breakfast", "bake", "meal prep"], ["dinner", "lunch", "breakfast", "meal"], [
        p("Choose", "For {t}, choose the easiest option with food you have.", 3, &["Open the fridge and cupboard.", "Pick the easiest thing."]),
        p("Cook", "Get the ingredients out, then follow one step at a time.", 25, &["Put the ingredients on the counter.", "Get one pan or plate.", "Do the first cooking step.", "Stay nearby while heat is on."]),
        p("Eat", "Turn off the heat, eat, and put leftovers away.", 10, &["Check the hob and oven are off.", "Sit and eat.", "Put leftovers in the fridge."]),
    ]),
    book!("forms", ["fill", "apply", "submit", "renew", "register", "file"], ["taxes", "tax", "application", "insurance"], [
        p("Open", "Open the form or site for {x}.", 3, &["Search for the official page or find the paper.", "Open it."]),
        p("Gather", "Put the ID and documents it asks for beside you.", 7, &["Read what it asks for.", "Fetch one document.", "Fetch the rest."]),
        p("Fill in", "Fill in the easy parts first, then the rest. Save often.", 20, &["Fill in your name and details.", "Do the next section.", "Note anything you cannot answer."]),
        p("Send", "Submit it and save the confirmation.", 3, &["Press submit.", "Screenshot the confirmation."]),
    ]),
    book!("cancel-return", ["cancel", "return", "refund", "unsubscribe"], [], [
        p("Find", "Find the order or account for {x}.", 4, &["Search your email for the name.", "Open the order or account page."]),
        p("Do it", "Use the cancel or return button, or contact them with one sentence.", 7, &["Look for Cancel or Return.", "If none, write: I want to cancel {x}."]),
        p("Proof", "Save the confirmation and note any deadline to post it.", 3, &["Screenshot it.", "Note any drop-off date."]),
    ]),
    book!("exercise", ["exercise", "work out", "workout", "stretch", "run", "jog", "go for", "walk"], ["gym", "workout", "yoga"], [
        p("Get ready", "Put on shoes or comfortable clothes for {t}.", 4, &["Find your shoes.", "Put them on."]),
        p("Move", "Do five easy minutes. You can stop after that.", 5, &["Start gently.", "Keep going for five minutes."]),
        p("Finish", "Carry on if it feels good, then drink some water.", 10, &["Carry on or stop.", "Drink water."]),
    ]),
    book!("self-care", ["shower", "brush", "bathe", "get dressed", "get ready", "take a shower"], [], [
        p("Set up", "Put a towel and clean clothes where you will use them.", 3, &["Get a towel.", "Get clean clothes."]),
        p("Do it", "Go to the bathroom and start: {t}.", 12, &["Walk to the bathroom.", "Turn on the water or pick up the brush.", "Do the basic version."]),
        p("Finish", "Get dressed and hang up the towel.", 4, &["Get dressed.", "Hang the towel."]),
    ]),
    book!("finding", ["find", "look for", "locate"], [], [
        p("Recall", "Say when you last had {x}.", 1, &["Think of the last time you used it."]),
        p("Search", "Check the last place, then pockets, bags and flat surfaces, one at a time.", 8, &["Check where you last had it.", "Check pockets.", "Check bags.", "Check tables and counters."]),
        p("Home", "Give it one fixed spot when you find it.", 1, &["Put it in its spot."]),
    ]),
    book!("decide", ["plan", "prepare", "decide", "choose", "research", "figure out"], [], [
        p("Name it", "Write what finished looks like for {t} in one sentence.", 3, &["Finish the sentence: this is done when..."]),
        p("Options", "List up to three options or parts. No more.", 7, &["Write one.", "Write a second.", "Stop at three."]),
        p("Pick", "Pick one that is good enough and write its first action.", 5, &["Circle one.", "Write the first thing you would physically do."]),
    ]),
];

/// Used when nothing else fits, so the person is never stopped by a question.
pub(crate) const GENERAL: Playbook = book!(
    "general",
    [],
    [],
    [
        p(
            "Start",
            "Go to where \u{201c}{t}\u{201d} happens, or open the app or file for it.",
            2,
            &[
                "Stand up, or wake your screen.",
                "Go to the place or open the thing."
            ]
        ),
        p(
            "Start",
            "Put out only what \u{201c}{t}\u{201d} needs.",
            3,
            &["Bring one thing you need.", "Bring anything else."]
        ),
        p(
            "Work",
            "Do the most obvious part of \u{201c}{t}\u{201d} for 10 minutes.",
            10,
            &[
                "Do one small physical action.",
                "Do the next one.",
                "Keep going until the timer ends."
            ]
        ),
        p(
            "Close",
            "If it is done, tick it off. If not, write the very next action.",
            2,
            &["Tick it off, or write what comes next."]
        ),
    ]
);
