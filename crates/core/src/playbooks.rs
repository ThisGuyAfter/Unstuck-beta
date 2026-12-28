//! Hand-written task knowledge. This is deterministic guidance, not AI.
//!
//! Each phase carries one instruction for "some help", several smaller actions for
//! "lots of help", and a group name. "A little help" merges phases by group, so
//! nothing is ever dropped.

pub(crate) struct Phase {
    pub group: &'static str,
    pub some: &'static str,
    pub minutes: u32,
    pub lots: &'static [&'static str],
}

pub(crate) struct Playbook {
    pub name: &'static str,
    /// The sentence must contain one of these verbs...
    pub verbs: &'static [&'static str],
    /// ...and one of these objects. Empty means the verb alone is enough.
    pub objects: &'static [&'static str],
    pub phases: &'static [Phase],
}

pub(crate) const fn p(
    group: &'static str,
    some: &'static str,
    minutes: u32,
    lots: &'static [&'static str],
) -> Phase {
    Phase {
        group,
        some,
        minutes,
        lots,
    }
}

const TIDY: &[&str] = &[
    "organize",
    "organise",
    "clean",
    "tidy",
    "declutter",
    "sort",
    "reset",
    "clear",
];

/// Order matters: the first match wins.
pub(crate) const PLAYBOOKS: &[Playbook] = &[
    Playbook {
        name: "closet",
        verbs: TIDY,
        objects: &["closet", "wardrobe", "clothes"],
        phases: &[
            p(
                "Set up",
                "Open the closet, take a quick look, and pick one shelf, rail or floor patch.",
                3,
                &[
                    "Open the closet door.",
                    "Look for 30 seconds without moving anything.",
                    "Point to one shelf, rail or patch of floor to start with.",
                ],
            ),
            p(
                "Set up",
                "Put dirty clothes from that section into the laundry.",
                4,
                &[
                    "Pick up one piece of clothing that is obviously dirty.",
                    "Put it in the laundry basket.",
                    "Repeat for the rest of that section.",
                ],
            ),
            p(
                "Sort",
                "Group what is left by type: tops, bottoms, layers, shoes.",
                8,
                &[
                    "Make space on the bed or floor.",
                    "Start one pile for tops.",
                    "Start one pile for bottoms.",
                    "Put everything else into its own type pile.",
                ],
            ),
            p(
                "Sort",
                "Set aside anything that no longer fits or you no longer want.",
                6,
                &[
                    "Label a bag 'leaving'.",
                    "Pick up one item and ask: does it fit, and do I wear it?",
                    "Bag the clear 'no' items. Unsure ones can stay.",
                ],
            ),
            p(
                "Put away",
                "Return the keepers, putting what you use most within easy reach.",
                8,
                &[
                    "Hang or fold your most-worn pile first.",
                    "Put it at the easiest height to reach.",
                    "Return the other piles one at a time.",
                ],
            ),
            p(
                "Put away",
                "Move the laundry and the 'leaving' bag out of the closet area.",
                3,
                &[
                    "Carry the laundry to the washer or hamper.",
                    "Put the 'leaving' bag by the door.",
                ],
            ),
        ],
    },
    Playbook {
        name: "photos",
        verbs: &[
            "organize",
            "organise",
            "clean",
            "sort",
            "delete",
            "declutter",
            "clear",
        ],
        objects: &["photos", "photo", "pictures", "screenshots"],
        phases: &[
            p(
                "Pick a batch",
                "Open your Photos app and choose one small group, such as screenshots.",
                3,
                &[
                    "Open the Photos app.",
                    "Find the Albums view.",
                    "Open one group, such as Screenshots.",
                ],
            ),
            p(
                "Review",
                "Select only the photos you are sure you do not need.",
                8,
                &[
                    "Tap Select.",
                    "Choose one photo you clearly do not need.",
                    "Keep selecting obvious ones until you reach twenty or run out.",
                ],
            ),
            p(
                "Remove",
                "Delete the selected photos, then check Recently Deleted before emptying it.",
                4,
                &[
                    "Delete the selected photos.",
                    "Open Recently Deleted.",
                    "Scan it for anything you want back.",
                ],
            ),
        ],
    },
    Playbook {
        name: "laundry-fold",
        verbs: &["fold", "put"],
        objects: &["laundry", "clothes", "washing"],
        phases: &[
            p(
                "Fold",
                "Bring the clean clothes to a flat surface and group them by type.",
                4,
                &[
                    "Carry the clean clothes to a bed or table.",
                    "Pull out all the socks.",
                    "Pull out all the tops.",
                ],
            ),
            p(
                "Fold",
                "Fold or hang one group at a time.",
                10,
                &[
                    "Fold one item.",
                    "Fold the rest of that group.",
                    "Start the next group.",
                ],
            ),
            p(
                "Put away",
                "Carry each stack to where it lives.",
                5,
                &[
                    "Pick up one stack.",
                    "Put it in its drawer or shelf.",
                    "Repeat with the next stack.",
                ],
            ),
        ],
    },
    Playbook {
        name: "laundry",
        verbs: &["do", "wash", "run", "start"],
        objects: &[
            "laundry", "clothes", "washing", "towels", "sheets", "bedding",
        ],
        phases: &[
            p(
                "Start the wash",
                "Gather what needs washing and separate anything that needs a different cycle.",
                5,
                &[
                    "Find your laundry basket.",
                    "Put the clothes from one spot into it.",
                    "Set aside delicates or anything that may bleed colour.",
                ],
            ),
            p(
                "Start the wash",
                "Load the washer, add detergent, choose a cycle and press start.",
                4,
                &[
                    "Carry the basket to the washer.",
                    "Put in one loose load.",
                    "Add detergent.",
                    "Choose the usual cycle and press start.",
                ],
            ),
            p(
                "Start the wash",
                "Set a reminder for when the cycle ends.",
                1,
                &["Set a reminder for when the washer finishes."],
            ),
            p(
                "Finish the load",
                "Move the clean load to the dryer or drying rack.",
                5,
                &[
                    "Open the washer.",
                    "Move the load to the dryer or rack.",
                    "Start the dryer or spread items out.",
                ],
            ),
            p(
                "Finish the load",
                "When dry, fold or hang the load and put it away.",
                12,
                &[
                    "Take the dry clothes out.",
                    "Fold or hang one type of item.",
                    "Put that stack away.",
                    "Repeat for the rest.",
                ],
            ),
        ],
    },
    Playbook {
        name: "kitchen",
        verbs: &[
            "organize", "organise", "clean", "tidy", "reset", "clear", "do", "wash",
        ],
        objects: &[
            "kitchen",
            "dishes",
            "counter",
            "counters",
            "countertop",
            "countertops",
            "sink",
        ],
        phases: &[
            p(
                "Clear",
                "Throw away food packaging and rubbish you can see.",
                3,
                &[
                    "Get a rubbish bag.",
                    "Put one piece of rubbish in it.",
                    "Keep going around the counter.",
                ],
            ),
            p(
                "Clear",
                "Gather dirty cups, plates and utensils beside the sink or dishwasher.",
                4,
                &[
                    "Carry one cup or plate to the sink.",
                    "Bring the rest of the cups.",
                    "Bring the plates and utensils.",
                ],
            ),
            p(
                "Wash",
                "Load the dishwasher or wash one batch by hand.",
                10,
                &[
                    "Empty the space you need in the dishwasher or drying rack.",
                    "Wash or load five items.",
                    "Do the rest of the batch.",
                ],
            ),
            p(
                "Finish",
                "Put away things with an obvious home, then wipe one counter.",
                7,
                &[
                    "Put one ingredient or item back where it lives.",
                    "Put away the rest of the obvious ones.",
                    "Wipe one section of counter.",
                ],
            ),
        ],
    },
    Playbook {
        name: "living-room",
        verbs: TIDY,
        objects: &["living", "lounge"],
        phases: &[
            p(
                "Clear",
                "Collect cups, dishes and rubbish from the living room.",
                5,
                &[
                    "Get a rubbish bag.",
                    "Put visible rubbish in it.",
                    "Take cups and dishes to the kitchen.",
                ],
            ),
            p(
                "Clear",
                "Put things that belong elsewhere into one basket.",
                5,
                &[
                    "Grab a basket or box.",
                    "Put one out-of-place item in it.",
                    "Keep going until the seats and floor look clearer.",
                ],
            ),
            p(
                "Reset",
                "Fold blankets, straighten cushions and clear one surface.",
                7,
                &[
                    "Fold one blanket.",
                    "Straighten the cushions.",
                    "Clear the coffee table.",
                ],
            ),
            p(
                "Return",
                "Empty the basket into the places those things live.",
                6,
                &[
                    "Carry the basket to one room.",
                    "Put away what belongs there.",
                    "Move to the next room.",
                ],
            ),
        ],
    },
    Playbook {
        name: "bedroom",
        verbs: TIDY,
        objects: &["bedroom"],
        phases: &[
            p(
                "Clear",
                "Put laundry and rubbish where they belong.",
                6,
                &[
                    "Pick up one piece of clothing and put it in the hamper.",
                    "Do the rest of the floor.",
                    "Bin any rubbish.",
                ],
            ),
            p(
                "Reset",
                "Make the bed or pull the bedding straight.",
                4,
                &[
                    "Pull up the sheet.",
                    "Pull up the blanket or duvet.",
                    "Put the pillows at the top.",
                ],
            ),
            p(
                "Reset",
                "Clear one bedside table or dresser top.",
                6,
                &[
                    "Choose one surface.",
                    "Take off anything that lives elsewhere.",
                    "Put those things away.",
                ],
            ),
        ],
    },
    Playbook {
        name: "bathroom",
        verbs: &["organize", "organise", "clean", "tidy", "reset", "scrub"],
        objects: &["bathroom"],
        phases: &[
            p(
                "Clear",
                "Remove used towels, rubbish and empty bottles.",
                4,
                &[
                    "Put used towels in the laundry.",
                    "Bin empty bottles and rubbish.",
                ],
            ),
            p(
                "Scrub",
                "Apply cleaner to the toilet, sink and shower, following each label.",
                4,
                &[
                    "Open a window or turn on the fan.",
                    "Apply toilet cleaner.",
                    "Apply the right cleaner to the sink and shower. Never mix products.",
                ],
            ),
            p(
                "Scrub",
                "Scrub and rinse the sink, mirror, shower and toilet.",
                15,
                &[
                    "Wipe the mirror.",
                    "Wipe and rinse the sink.",
                    "Scrub and rinse the shower or tub.",
                    "Scrub the toilet and flush.",
                ],
            ),
            p(
                "Finish",
                "Hang a fresh towel and take the rubbish out.",
                3,
                &["Hang a clean towel.", "Take out the rubbish bag."],
            ),
        ],
    },
    Playbook {
        name: "desk",
        verbs: TIDY,
        objects: &["desk", "workspace"],
        phases: &[
            p(
                "Clear",
                "Remove cups, dishes and rubbish from the desktop.",
                3,
                &[
                    "Take one cup or dish to the kitchen.",
                    "Bin the visible rubbish.",
                ],
            ),
            p(
                "Clear",
                "Stack loose papers in one pile without reading them.",
                3,
                &["Pick up one paper.", "Stack the rest on top of it."],
            ),
            p(
                "Reset",
                "Put everyday tools back within reach and wipe the surface.",
                7,
                &[
                    "Choose the things you use daily.",
                    "Give each one a spot.",
                    "Move the others off the desk.",
                    "Wipe the clear surface.",
                ],
            ),
        ],
    },
    Playbook {
        name: "email-inbox",
        verbs: &[
            "organize", "organise", "clean", "clear", "sort", "check", "triage", "do", "answer",
        ],
        objects: &["email", "emails", "inbox"],
        phases: &[
            p(
                "Triage",
                "Open your inbox and look only at the newest ten messages.",
                3,
                &[
                    "Open your email.",
                    "Scroll to the top.",
                    "Stop your eyes at the tenth message.",
                ],
            ),
            p(
                "Triage",
                "Archive or delete the ones needing nothing from you.",
                5,
                &[
                    "Pick one that needs nothing.",
                    "Archive or delete it.",
                    "Repeat through the ten.",
                ],
            ),
            p(
                "Act",
                "Flag what needs a reply and answer the quickest one.",
                8,
                &[
                    "Flag the messages needing a reply.",
                    "Open the quickest one.",
                    "Send a short answer.",
                ],
            ),
        ],
    },
    Playbook {
        name: "email-reply",
        verbs: &["reply", "answer", "respond", "email", "write", "send"],
        objects: &["email", "emails", "message"],
        phases: &[
            p(
                "Read",
                "Open the message and note what they are asking for.",
                3,
                &[
                    "Open your mail or messages app.",
                    "Find that one message.",
                    "Read it once.",
                    "Say in a few words what they need from you.",
                ],
            ),
            p(
                "Write",
                "Write a rough reply that answers it.",
                6,
                &[
                    "Tap Reply.",
                    "Type a greeting.",
                    "Write one sentence that answers the main question.",
                    "Add only what else they need.",
                ],
            ),
            p(
                "Send",
                "Check names and dates, then send it or save the draft.",
                2,
                &["Check names and dates.", "Press Send, or save the draft."],
            ),
        ],
    },
    Playbook {
        name: "phone-call",
        verbs: &["call", "phone", "ring"],
        objects: &[],
        phases: &[
            p(
                "Prepare",
                "Find the number and write one line about why you are calling.",
                3,
                &[
                    "Find the number.",
                    "Write down why you are calling.",
                    "Have your calendar or any details nearby.",
                ],
            ),
            p(
                "Call",
                "Make the call. Reading your line out loud is fine.",
                8,
                &[
                    "Press call.",
                    "Say your one line.",
                    "If nobody answers, leave a short message or note when to retry.",
                ],
            ),
            p(
                "Wrap up",
                "Write down the outcome and anything you agreed to do.",
                2,
                &["Note any date, time or next action."],
            ),
        ],
    },
    Playbook {
        name: "paperwork",
        verbs: &[
            "sort", "organize", "organise", "do", "handle", "open", "file", "pay", "deal", "clear",
        ],
        objects: &[
            "mail",
            "paperwork",
            "bills",
            "bill",
            "documents",
            "forms",
            "form",
            "papers",
        ],
        phases: &[
            p(
                "Sort",
                "Gather the papers and pull out anything with a deadline or payment.",
                7,
                &[
                    "Put the papers in one pile.",
                    "Look at the top item only for a date or amount.",
                    "Put dated items in a 'soon' pile.",
                    "Repeat down the stack.",
                ],
            ),
            p(
                "Act",
                "Deal with the most urgent item: pay, reply, sign or call.",
                10,
                &[
                    "Open the most urgent item.",
                    "Say its next action: pay, reply, sign or call.",
                    "Do it, or set a reminder for it.",
                ],
            ),
            p(
                "Park",
                "Put the rest in one folder you will recognise.",
                3,
                &[
                    "Find a folder or envelope.",
                    "Put the remaining papers in it.",
                    "Put it somewhere visible.",
                ],
            ),
        ],
    },
    Playbook {
        name: "unpacking",
        verbs: &["unpack"],
        objects: &["bag", "bags", "backpack", "suitcase", "luggage"],
        phases: &[
            p(
                "Empty",
                "Open the bag and take out anything damp, edible or urgent first.",
                3,
                &[
                    "Open the bag.",
                    "Take out food, wet things and medication.",
                    "Put each where it belongs.",
                ],
            ),
            p(
                "Empty",
                "Move dirty clothes to the laundry.",
                3,
                &["Pull out worn clothes.", "Put them in the hamper."],
            ),
            p(
                "Put away",
                "Return everything else to its usual place and store the bag.",
                10,
                &[
                    "Take out one item.",
                    "Put it away.",
                    "Repeat until the bag is empty.",
                    "Put the bag where it is stored.",
                ],
            ),
        ],
    },
    Playbook {
        name: "packing",
        verbs: &["pack"],
        objects: &[
            "bag", "bags", "backpack", "suitcase", "luggage", "trip", "holiday", "vacation",
        ],
        phases: &[
            p(
                "Plan",
                "Check where you are going, the weather and how long for.",
                4,
                &[
                    "Look at the date you leave and return.",
                    "Check the weather there.",
                ],
            ),
            p(
                "Pack",
                "Pack clothes for each day plus a spare.",
                10,
                &[
                    "Get your bag out and open it.",
                    "Pack underwear and socks.",
                    "Pack tops and bottoms.",
                    "Add one spare set.",
                ],
            ),
            p(
                "Pack",
                "Add toiletries, chargers and any medication.",
                6,
                &["Pack toiletries.", "Pack chargers.", "Pack medication."],
            ),
            p(
                "Check",
                "Check keys, wallet, tickets and documents, then close the bag.",
                4,
                &[
                    "Check keys and wallet.",
                    "Check tickets and documents.",
                    "Close the bag.",
                ],
            ),
        ],
    },
];
