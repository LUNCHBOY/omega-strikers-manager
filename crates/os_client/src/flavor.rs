#![allow(dead_code)]
//! Flavor text for the Club Manager roguelite layer: event narration, Striker reactions,
//! taglines, Coach Relic and card flavor, and Coach turn lines. Pure static strings; the UI
//! shows mechanical numbers separately, so nothing here restates them.

use os_core::{CardId, ClubEventCategory, ClubEventId, CoachRelicId, StrikerId};

/// 1–2 sentence present-tense narration shown in a visual-novel dialogue box when the event is selected. <= 150 chars.
pub fn event_flavor(ev: ClubEventId) -> &'static str {
    match ev {
        // Stat training
        ClubEventId::IronBodyDrill => "A rooftop gym above the sky-tram line, a padded wall, a weighted vest. You call out every impact until the wall stops winning.",
        ClubEventId::HeavyHitClinic => "The clinic's impact dummy lights up neon with every blow. Your Striker keeps swinging until the glow stops flickering and holds.",
        ClubEventId::CardioCircuit => "Dawn laps along the Ahten boardwalk, past shuttered cafes and the first sky-tram of the day. Nobody talks after the third mile.",
        ClubEventId::SprintFootwork => "Cones on a street court under a pastel overpass. Short bursts, hard cuts, sneakers squealing until the court lights blink on.",
        ClubEventId::TapeStudyLab => "Blinds down, replay looping. You pause on a rival's habit and tap the screen twice. Your Striker starts taking notes.",
        ClubEventId::GravityChamber => "The rented chamber hums and the air turns to lead. Every step is a fight; every swing feels like dragging the Core uphill.",
        ClubEventId::CryoReflexPod => "Frost creeps up the pod glass as light cues fire from every angle. React, reset, react. The cold keeps the mind sharp.",
        ClubEventId::GoalieCreaseClinic => "A launcher fires at the crease from every angle. Your Goalie learns to read the shooter's shoulders, not the Core.",
        ClubEventId::MidfieldTempoLab => "Metronome lights pulse across the floor tiles. Your Midfielder threads passes on the beat, then learns when to break it.",
        ClubEventId::StrikerFinishingCamp => "Shot after shot on an empty practice pitch. One rule: no goal counts unless it would beat a real Goalie.",
        ClubEventId::FullSquadConditioning => "Three Strikers, one hill, one whistle. The view of Ahten from the top is the only reward, and it's enough.",
        ClubEventId::ComebackFilmSession => "Lights off, last match on the screen. Nobody looks away from the moment it slipped. Then you rewind and fix it.",
        ClubEventId::PlayoffChampionshipCamp => "Phones locked away, the training ground sealed off from the city. One week, one goal: be ready for the finals.",
        // Relationship
        ClubEventId::DuoWallSparring => "Two Strikers, one padded wall, trading shoves until someone laughs first. Respect gets earned one knockback at a time.",
        ClubEventId::DuoPassAndMove => "Give and go, give and go. Somewhere past the twentieth rep they stop calling for the Core and just know.",
        ClubEventId::DuoBobaHangout => "A corner cafe with pastel awnings and a window seat. Two drinks, no tactics talk, just the city drifting past.",
        ClubEventId::DuoArcadeRivalry => "Neon cabinets, a high-score board, and two Strikers who refuse to lose. The arcade owner stops counting rematches.",
        ClubEventId::TeamHotpotNight => "A bubbling pot in the clubhouse kitchen, steam fogging the windows. Someone always steals the last dumpling.",
        ClubEventId::LockerRoomIcebreaker => "Two teammates who barely talk end up on the same bench. You hand them a deck of cards and quietly leave the room.",
        ClubEventId::SynchronizedComboLab => "A motion-capture floor traces every step. Your bonded pair runs the combo until their two paths become one line.",
        // Credits
        ClubEventId::AhtenSponsorShoot => "Studio lights, a pastel backdrop, and a sponsor rep with very specific notes. Smile, hold the pose, sell the drink.",
        ClubEventId::ClarionTechShowcase => "Clarion's glass atrium, a crowd of engineers, a demo pitch. Show their prototype gear what a real Striker can do.",
        ClubEventId::StreetShowmatchPurse => "A chalk-lined court under the sky-tram tracks. The crowd puts up the purse; your Forward puts on the show.",
        ClubEventId::MerchAutographSigning => "A line of fans curls around the plaza fountain. Every jersey signed, every photo taken, every name remembered.",
        ClubEventId::BoostersFundraiserGala => "Chandeliers, a string quartet, and donors who want to shake a winner's hand. Dress code: club colors.",
        ClubEventId::EquipmentLiquidation => "Old cones, worn gear, a drill nobody runs anymore. You haul it all to the swap market and come back lighter.",
        ClubEventId::UndefeatedMediaFrenzy => "Cameras at the clubhouse gate, reporters in the cafe. The streak is the story, and every sponsor wants in.",
        // Striker cards
        ClubEventId::AcademyGuestMentor => "A retired pro drops by the training ground, watches one drill, and quietly shows your Striker a better way.",
        ClubEventId::SecretScrollArchive => "The league's playbook vault: climate-controlled, badge-locked, and full of moves no one has run in years.",
        ClubEventId::SignatureAnvilSession => "Technicians strip your Striker's gear down to the frame. When it goes back together, the signature move hits different.",
        ClubEventId::PrecisionDeckTrim => "You lay every drill card on the table and slide the dead weight off the edge. Less to think about, more to do.",
        ClubEventId::MirrorImageDrill => "Mirror walls on every side. Your Striker repeats a signature move until the reflections stop looking rehearsed.",
        ClubEventId::CrossKitBreakthrough => "A scrappy intra-squad scrimmage. Midway through, someone tries something new, and suddenly everyone is improvising.",
        // Coach playbook
        ClubEventId::ChalkboardSymposium => "Coaches from across the league pack a lecture hall, chalk dust hanging in the light. You leave with a page of ideas.",
        ClubEventId::VeteranCoachClinic => "An old coach with a whistle older than your Strikers walks you through one play. It changes how you see the pitch.",
        ClubEventId::RivalTapeIntercept => "A scout slides a drive across the cafe table: a rival's sideline calls, recorded from the stands. Use it well.",
        ClubEventId::LeagueEquipmentGrant => "League officials crack open a crate of sanctioned sideline tech. Your club's name is on the requisition form.",
        ClubEventId::TouchlineAudibleDrill => "You shout a code word mid-drill and all three Strikers pivot at once. Again. Again. Until it's instinct.",
        // Story chain: Clarion
        ClubEventId::ClarionChain1Invite => "A sleek envelope stamped with Clarion's logo arrives at the clubhouse. Their R&D wing wants one Striker for a private trial.",
        ClubEventId::ClarionChain2Calibration => "High in Clarion's tower, engineers wire your Striker into a Core calibration rig. The readings climb past anything on file.",
        ClubEventId::ClarionChain3Breakthrough => "The final trial. The rig overloads, the lab goes white, and your Striker walks out with something Clarion can't sell.",
        // Story chain: Street
        ClubEventId::StreetChain1Qualifier => "Word moves fast through the alleys: an underground tournament, invite only. Your squad shows up and takes a spot.",
        ClubEventId::StreetChain2Showdown => "Lantern-lit courts beneath the city. The street's best crew calls your Striker out by name, and the crowd goes quiet.",
        ClubEventId::StreetChain3Champion => "The final whistle echoes off the alley walls. The street crown is yours, and every crew in Ahten knows your club.",
        // Story chain: Docuseries
        ClubEventId::DocuChain1Pilot => "A film crew shadows two of your Strikers through a training day. Mics clipped on, every joke on the record.",
        ClubEventId::DocuChain2Spotlight => "The crew is back for prime time, lenses on one Striker's story. The edit makes Ahten City fall for them.",
        ClubEventId::DocuChain3Premiere => "The docuseries premieres on the arena's giant screens. Your squad watches from the stands as the city cheers.",
    }
}

/// In-character line the Striker says after finishing an event of this category. <= 90 chars.
pub fn striker_reaction(id: StrikerId, cat: ClubEventCategory) -> &'static str {
    use ClubEventCategory as C;
    match (id, cat) {
        (StrikerId::Dubu, C::StatTraining) => "Good work today. My legs feel like fresh tofu. Is it lunch now?",
        (StrikerId::Dubu, C::Relationship) => "Friends who eat together play together. I'll make extra soup next time.",
        (StrikerId::Dubu, C::Credits) => "Coach, maybe a little of this goes to the kitchen? For team spirit.",
        (StrikerId::Dubu, C::StrikerCards) => "New move feels nice and solid. Like pressing tofu just right.",
        (StrikerId::Dubu, C::CoachPlaybook) => "I don't understand all the arrows, but I trust you, Coach.",
        (StrikerId::Dubu, C::StoryChain) => "Big day. I'll remember this one. And what we ate after.",

        (StrikerId::Estelle, C::StatTraining) => "Adequate. Again tomorrow, at dawn, before the city wakes.",
        (StrikerId::Estelle, C::Relationship) => "Their company was... tolerable. Do not repeat that to them.",
        (StrikerId::Estelle, C::Credits) => "Funding is a means. Spend it on precision, not spectacle.",
        (StrikerId::Estelle, C::StrikerCards) => "Every facet sharpened. They won't see the shot until it lands.",
        (StrikerId::Estelle, C::CoachPlaybook) => "A sound plan. Elegant, even. Do try to keep up with it, Coach.",
        (StrikerId::Estelle, C::StoryChain) => "Let them remember this. Ice holds its shape a long time.",

        (StrikerId::Juliette, C::StatTraining) => "That's it? I barely broke a sweat. Okay, maybe a little.",
        (StrikerId::Juliette, C::Relationship) => "Good partner. Next time, try to keep up with me, yeah?",
        (StrikerId::Juliette, C::Credits) => "Cash in hand. Can we get the good protein snacks now?",
        (StrikerId::Juliette, C::StrikerCards) => "New combo, new fire. Somebody step in the ring so I can test it.",
        (StrikerId::Juliette, C::CoachPlaybook) => "Nice plays, Coach. I'm still punching whatever's closest, though.",
        (StrikerId::Juliette, C::StoryChain) => "Told you I'd win. Now let's go find someone tougher.",

        (StrikerId::Kai, C::StatTraining) => "That burned in the best way. Run it again, I'm still warm.",
        (StrikerId::Kai, C::Relationship) => "Not bad. You kept up. Barely. Rematch whenever you want.",
        (StrikerId::Kai, C::Credits) => "Get paid, light it up. Simple. Who's next?",
        (StrikerId::Kai, C::StrikerCards) => "Hotter, faster, brighter. Nobody's standing in front of this.",
        (StrikerId::Kai, C::CoachPlaybook) => "Fine, I'll run the plan. As long as it ends with me scoring.",
        (StrikerId::Kai, C::StoryChain) => "They'll be talking about this one for weeks. As they should.",

        (StrikerId::Era, C::StatTraining) => "Sweat is so unglamorous. Still, I feel a little more wicked.",
        (StrikerId::Era, C::Relationship) => "I like them. I might even hex someone on their behalf.",
        (StrikerId::Era, C::Credits) => "Coins. Shiny, clinking coins. The butterflies approve.",
        (StrikerId::Era, C::StrikerCards) => "Oh, this spell is delightful. Someone is going to regret it.",
        (StrikerId::Era, C::CoachPlaybook) => "A plan with secrets folded inside. Now you're speaking my language.",
        (StrikerId::Era, C::StoryChain) => "What a tale. I'd curse the ending if it weren't so perfect.",

        (StrikerId::X, C::StatTraining) => "Pain is fuel. Give me more.",
        (StrikerId::X, C::Relationship) => "They hit back. Good. I will fight beside them.",
        (StrikerId::X, C::Credits) => "Credits don't bleed. Find me a fight worth having.",
        (StrikerId::X, C::StrikerCards) => "A new way to break things. The next one gets to test it.",
        (StrikerId::X, C::CoachPlaybook) => "Plans end when the first hit lands. Then I take over.",
        (StrikerId::X, C::StoryChain) => "Another trial survived. Bring the next one.",
        (StrikerId::Juno, C::StatTraining) => "We bounced higher that time. Again, please.",
        (StrikerId::Juno, C::Relationship) => "My friends all found a friend today.",
        (StrikerId::Juno, C::Credits) => "Do the little ones get pocket money too?",
        (StrikerId::Juno, C::StrikerCards) => "I think this one wants to play.",
        (StrikerId::Juno, C::CoachPlaybook) => "Pass to the one with the biggest grin. That's me.",
        (StrikerId::Juno, C::StoryChain) => "I liked the part where everyone came back.",
        (StrikerId::Asher, C::StatTraining) => "Another set. My arms can take it.",
        (StrikerId::Asher, C::Relationship) => "You look after them, they look after you.",
        (StrikerId::Asher, C::Credits) => "That should cover the next round of repairs.",
        (StrikerId::Asher, C::StrikerCards) => "Let's see how this holds up under pressure.",
        (StrikerId::Asher, C::CoachPlaybook) => "I've got the posts. You take the open lane.",
        (StrikerId::Asher, C::StoryChain) => "We made it through together. That's enough for me.",
        (StrikerId::Atlas, C::StatTraining) => "A fraction faster. Sometimes that is all we need.",
        (StrikerId::Atlas, C::Relationship) => "I know where they'll be before I turn around.",
        (StrikerId::Atlas, C::Credits) => "Our budget has a little more room for error.",
        (StrikerId::Atlas, C::StrikerCards) => "Interesting. I can shorten the recovery window.",
        (StrikerId::Atlas, C::CoachPlaybook) => "Give me the signal at the first sign of trouble.",
        (StrikerId::Atlas, C::StoryChain) => "For once, I would keep the ending exactly as it is.",
        (StrikerId::Luna, C::StatTraining) => "I shaved a whole second off the countdown.",
        (StrikerId::Luna, C::Relationship) => "Fine, I'll let them hold the launch button.",
        (StrikerId::Luna, C::Credits) => "That's enough for the good fuel.",
        (StrikerId::Luna, C::StrikerCards) => "It's only experimental until it works.",
        (StrikerId::Luna, C::CoachPlaybook) => "I've got the trajectory. Someone else catch the rebound.",
        (StrikerId::Luna, C::StoryChain) => "That went almost exactly like my simulation.",
        (StrikerId::Drekar, C::StatTraining) => "Even my shadow is getting quicker.",
        (StrikerId::Drekar, C::Relationship) => "I trust them to keep my flank clear.",
        (StrikerId::Drekar, C::Credits) => "Payment received. Where's the next job?",
        (StrikerId::Drekar, C::StrikerCards) => "They won't know what hit them until the replay.",
        (StrikerId::Drekar, C::CoachPlaybook) => "I'll take the route they forgot to cover.",
        (StrikerId::Drekar, C::StoryChain) => "Good work. We left no trace.",
        (StrikerId::AiMi, C::StatTraining) => "New personal best. Screenshot that.",
        (StrikerId::AiMi, C::Relationship) => "I suppose we can stay in the same party.",
        (StrikerId::AiMi, C::Credits) => "Finally, enough for a decent upgrade.",
        (StrikerId::AiMi, C::StrikerCards) => "Already added it to my shortcuts.",
        (StrikerId::AiMi, C::CoachPlaybook) => "I can work with this. Just keep the comms clear.",
        (StrikerId::AiMi, C::StoryChain) => "Wait, is there a secret ending?",
        (StrikerId::Rune, C::StatTraining) => "My shadow finally kept pace with me.",
        (StrikerId::Rune, C::Relationship) => "It helps to have someone else around.",
        (StrikerId::Rune, C::Credits) => "I'll put some aside for later.",
        (StrikerId::Rune, C::StrikerCards) => "We can both feel this one.",
        (StrikerId::Rune, C::CoachPlaybook) => "You take the light. We'll cover the rest.",
        (StrikerId::Rune, C::StoryChain) => "I wish I knew which of us remembered that.",
        (StrikerId::Zentaro, C::StatTraining) => "My footing held through the last turn.",
        (StrikerId::Zentaro, C::Relationship) => "Our timing is starting to match.",
        (StrikerId::Zentaro, C::Credits) => "Good. My blade needs a new wrap.",
        (StrikerId::Zentaro, C::StrikerCards) => "I'd like to practice that draw once more.",
        (StrikerId::Zentaro, C::CoachPlaybook) => "One opening is all I need. Show me where.",
        (StrikerId::Zentaro, C::StoryChain) => "I'll remember what they taught me.",
        (StrikerId::Rasmus, C::StatTraining) => "Excellent. A little more reach never hurts.",
        (StrikerId::Rasmus, C::Relationship) => "How convenient to have such willing partners.",
        (StrikerId::Rasmus, C::Credits) => "A respectable return on our investment.",
        (StrikerId::Rasmus, C::StrikerCards) => "What a charming little surprise for our visitors.",
        (StrikerId::Rasmus, C::CoachPlaybook) => "Leave that lane open. I want them to take it.",
        (StrikerId::Rasmus, C::StoryChain) => "An intriguing result. Let's see if we can repeat it.",
        (StrikerId::Finii, C::StatTraining) => "Did you see me switch hands? Good. You weren't supposed to.",
        (StrikerId::Finii, C::Relationship) => "They agreed to get in the box a second time.",
        (StrikerId::Finii, C::Credits) => "I found most of it behind your ear.",
        (StrikerId::Finii, C::StrikerCards) => "Go on, pick a card. I already know which one.",
        (StrikerId::Finii, C::CoachPlaybook) => "When I bow, check the other side of the pitch.",
        (StrikerId::Finii, C::StoryChain) => "You kept the ticket stub? Here, I'll sign it.",
        (StrikerId::Kazan, C::StatTraining) => "One hundred swings. The umbrella survived this time.",
        (StrikerId::Kazan, C::Relationship) => "Room for two under here. Mind the tip.",
        (StrikerId::Kazan, C::Credits) => "Set a little aside for repairs. You'll see why.",
        (StrikerId::Kazan, C::StrikerCards) => "They flinch when it opens. Wait until it closes.",
        (StrikerId::Kazan, C::CoachPlaybook) => "I'll take the crowded lane. I like company.",
        (StrikerId::Kazan, C::StoryChain) => "We got out before the rain. Pity.",
        (StrikerId::Mako, C::StatTraining) => "My left hand finally hits as hard as my right.",
        (StrikerId::Mako, C::Relationship) => "They kept the beat even after I put the sticks down.",
        (StrikerId::Mako, C::Credits) => "Get the big drum. We'll figure out the stairs.",
        (StrikerId::Mako, C::StrikerCards) => "Listen for the pause just before the big hit.",
        (StrikerId::Mako, C::CoachPlaybook) => "I'll count us in from the goal line.",
        (StrikerId::Mako, C::StoryChain) => "Even the people outside were clapping along.",
        (StrikerId::Nao, C::StatTraining) => "Again. I want to know if I can repeat that under pressure.",
        (StrikerId::Nao, C::Relationship) => "I took tomorrow morning off the schedule. We earned it.",
        (StrikerId::Nao, C::Credits) => "I negotiated a bonus for every clean sheet.",
        (StrikerId::Nao, C::StrikerCards) => "I've already marked the best spots to deploy it.",
        (StrikerId::Nao, C::CoachPlaybook) => "One adjustment. Give our forward a second exit.",
        (StrikerId::Nao, C::StoryChain) => "Keep this one out of the minutes. Just between us.",
        (StrikerId::Octavia, C::StatTraining) => "One more lap. I almost had the perfect loop.",
        (StrikerId::Octavia, C::Relationship) => "I caught myself humming their part on the way home.",
        (StrikerId::Octavia, C::Credits) => "That covers the studio until sunrise.",
        (StrikerId::Octavia, C::StrikerCards) => "Hear that little skip? That's where I change direction.",
        (StrikerId::Octavia, C::CoachPlaybook) => "Keep the Core coming back to me. I can build on this.",
        (StrikerId::Octavia, C::StoryChain) => "I saved a recording. You can hear us laughing at the end.",
        (StrikerId::Vyce, C::StatTraining) => "That last hit rattled the lights. Let's do it again.",
        (StrikerId::Vyce, C::Relationship) => "You know what? They can have the solo.",
        (StrikerId::Vyce, C::Credits) => "New strings, spare amp, and dinner's on me.",
        (StrikerId::Vyce, C::StrikerCards) => "Try this with the volume all the way up.",
        (StrikerId::Vyce, C::CoachPlaybook) => "Leave me a gap in the middle. I'll bring the thunder.",
        (StrikerId::Vyce, C::StoryChain) => "I thought we were done. Then they started chanting our names.",
    }
}

/// Head coach's line after finishing a Coach-scope event of this category. <= 90 chars.
pub fn coach_reaction(cat: ClubEventCategory) -> &'static str {
    match cat {
        ClubEventCategory::StatTraining => "Sore legs today, fresh legs on match day. That's the trade.",
        ClubEventCategory::Relationship => "Talent wins points. Trust wins seasons. We bought a little trust today.",
        ClubEventCategory::Credits => "Money in the bank. Doesn't score goals, but it keeps the lights on.",
        ClubEventCategory::StrikerCards => "New tools are nice. Knowing when to use them is the real work.",
        ClubEventCategory::CoachPlaybook => "Another page in the book. The trick is never letting them read it.",
        ClubEventCategory::StoryChain => "Chapters like this are why I still carry a whistle.",
    }
}

/// One-line in-character tagline for each Striker (shown on the squad draft). <= 70 chars.
pub fn striker_tagline(id: StrikerId) -> &'static str {
    match id {
        StrikerId::Dubu => "I'll guard the goal. Somebody bring the soondubu.",
        StrikerId::Estelle => "One shot, cut from crystal. That is all it takes.",
        StrikerId::Juliette => "Fists of fire, feet of lightning. Try and keep up.",
        StrikerId::Kai => "Light 'em up. I'll handle the rest.",
        StrikerId::Era => "Fly with me, little butterfly. Or fall under my spell.",
        StrikerId::X => "Find me something strong. I'll break it.",
        StrikerId::Juno => "One little blob. Then another. Then a whole team.",
        StrikerId::Asher => "Stay behind my shields. I'll make room.",
        StrikerId::Atlas => "Every shot gives us time to change the outcome.",
        StrikerId::Luna => "Clear the launch pad. I did the math twice.",
        StrikerId::Drekar => "They'll see the shot. They won't see me.",
        StrikerId::AiMi => "Try to keep up. I already skipped the tutorial.",
        StrikerId::Rune => "The two of us only need one opening.",
        StrikerId::Zentaro => "One clean cut can change the whole match.",
        StrikerId::Rasmus => "Step a little closer. That's far enough.",
        StrikerId::Finii => "Keep your eyes on the Core. Both of them.",
        StrikerId::Kazan => "Funny how fast a crowd clears when I open this.",
        StrikerId::Mako => "On the fourth beat, hit it as hard as you can.",
        StrikerId::Nao => "I know their formation. Let's give them a reason to change it.",
        StrikerId::Octavia => "Give me a rhythm and a little room to move.",
        StrikerId::Vyce => "Anyone in the front row need earplugs?",
    }
}

/// 1 line of flavor per Coach Relic. <= 90 chars.
pub fn relic_flavor(r: CoachRelicId) -> &'static str {
    match r {
        CoachRelicId::TouchlineMegaphone => "Hear that voice from the touchline and your legs find another gear.",
        CoachRelicId::TrashTalkMic => "Every word lands. Every word gets under a rival's skin.",
        CoachRelicId::ChronoWhistle => "One sharp note, and the next call comes a breath sooner.",
        CoachRelicId::LaminatedPlaybook => "Coffee-stained, rain-proof, and dog-eared on all the right pages.",
        CoachRelicId::TacticalHeadset => "Voices in your ear, and room on the clipboard for one more idea.",
        CoachRelicId::SnapAudible => "Change the call mid-point and watch your Striker snap into it.",
        CoachRelicId::ExtraPracticeKeys => "A spare key to the training ground. The lights stay on late.",
        CoachRelicId::GoldSponsorship => "A sponsor logo on every jersey and a payout after every whistle.",
        CoachRelicId::MascotCharm => "A plush club mascot on a keyring. Teammates swear it brings them closer.",
        CoachRelicId::AnalystLens => "Every frame annotated. Every mistake becomes a lesson.",
        CoachRelicId::ConditioningShaker => "Whatever's in it tastes terrible. Nobody gets knocked over at kickoff.",
        CoachRelicId::ClutchStopwatch => "Stopped at the moment the barrier broke. Breathe. Go again.",
    }
}

/// 1 line of flavor per card. <= 90 chars.
pub fn card_flavor(id: CardId) -> &'static str {
    match id {
        // Juliette: Fire Fist / Tempo Brawler / Judoist
        CardId::JulietteFirePunch => "\"Warm-up's over.\" One jab, and the air smells like smoke.",
        CardId::JulietteFireSurge => "She's through the crowd before anyone feels the heat.",
        CardId::JulietteFirePrison => "Fist to the turf. The ring of flame says nobody leaves.",
        CardId::JulietteCombustionKick => "\"Every spark I left on you? Now it goes off.\"",
        CardId::JulietteTempoPunch => "Jab, grin, jab again. She's just finding the rhythm.",
        CardId::JulietteTempoKick => "The kick stops on contact. The tempo doesn't.",
        CardId::JulietteFlurry => "Fists blur, then one spinning heel ends the conversation.",
        CardId::JulietteTempoCounter => "\"Too slow.\" She slips the hit and is already behind you.",
        CardId::JulietteForcePalm => "An open palm, a low hum, and the ground starts to shake.",
        CardId::JulietteDashKick => "Weight forward, weight back. The kick decides which.",
        CardId::JulietteGrapple => "Grab, pivot, throw. Judo doesn't need fire to burn.",
        CardId::JulietteSlamDown => "Up into the sky over Ahten, then straight back down.",
        // Kai: Burn
        CardId::KaiFireBarrage => "\"One, two, three.\" Magenta bolts stitch a line across the pitch.",
        CardId::KaiBlazingPace => "He runs. The ground behind him keeps burning.",
        CardId::KaiIgnitionZone => "A flicker on the turf. A heartbeat. Then the whole patch goes up.",
        CardId::KaiInfernus => "\"Stand right there.\" The fireball is already halfway across.",
        // Kai: Sniper
        CardId::KaiMarksmanBolt => "Breath held, flame narrowed to a needle. One clean shot.",
        CardId::KaiFireWall => "A curtain of violet flame. Shoot through it and it answers threefold.",
        CardId::KaiSprint => "\"Catch me? Sure. Eventually.\"",
        CardId::KaiSalvo => "He hangs in the air for a heartbeat, then the whole map lights up.",
        // Kai: Shot Caller
        CardId::KaiCalledShot => "\"Watch this, then pick it up.\" The bolt lands right where he said.",
        CardId::KaiPickUpThePace => "\"Move it, move it. We're winning this point.\"",
        CardId::KaiGetOff => "\"Back off.\" A ring of heat clears the space around him.",
        CardId::KaiKingsPlan => "\"Forget the plan. I am the plan.\"",
        // Era: Dark Magicks
        CardId::BewitchingBeam => "A violet ray, a giggle, and suddenly the target feels very small.",
        CardId::EraBewitchingPulse => "Two hexed rings ripple outward. Nothing good happens to those inside.",
        CardId::EraDarkPotents => "\"Hold still, little Core.\" It obeys. So does the curse.",
        CardId::EraEvilVortex => "The sky over the arena darkens as a hexstorm tears across it.",
        // Era: Treasured Ally
        CardId::EraEnchantingBeam => "The same beam, sweeter intent. Allies it touches stand taller.",
        CardId::EraEnchantingPulse => "Twin rings of soft light. Friends inside feel their strength rise.",
        CardId::EraBrightPotents => "The Core hangs frozen while her team glows with borrowed power.",
        CardId::EraSacredVortex => "A radiant storm sweeps the map, lifting allies and scattering foes.",
        // Era: Butterfly Master
        CardId::EraButterfly => "A flutter of wings, a light shove. Another butterfly joins the swarm.",
        CardId::EraSwarmRelease => "\"Go on, my darlings.\" The swarm finds every target.",
        CardId::EraSwarmFlight => "Carried on a cloud of wings, she drifts above the fray.",
        CardId::EraSwarmDestruction => "Every butterfly at once: a storm of wings over the whole arena.",
        // X: Berserker
        CardId::XFuriousPunch => "Bleeding makes him meaner. Hitting makes him whole.",
        CardId::BellRinger => "The swing's edge rings like a struck bell. So do skulls.",
        CardId::XBullLunge => "Head down, full charge. Whatever he hits comes with him.",
        CardId::XBloodGod => "\"Take it. Take all of it.\" He pays in blood and comes back hungrier.",
        // X: Slayer
        CardId::XChainWhip => "Left snap, right snap. Every trophy lengthens the chain.",
        CardId::XDeathringer => "A wide cleave that quickens with every fallen foe.",
        CardId::XDeathcharge => "The hunt speeds up. So does the charge.",
        CardId::XSlayer => "Every KO is a trophy. Every trophy makes him stronger.",
        // X: Iron Brawler
        CardId::XPull => "A grip like a vice. \"Come here.\"",
        CardId::XPound => "Point blank. One fist. No second question.",
        CardId::XLeap => "He drops out of the sky and the ground stops moving under you.",
        CardId::XIronWall => "He grows, he hardens, he stops caring what hits him.",
        // Estelle: Sniper
        CardId::EstelleChargedShot => "\"Hold still.\" A crystal beam cuts the pitch in half.",
        CardId::EstelleWarpShot => "A glint of ice where she stood, a shot from where she lands.",
        CardId::EstelleReflectionPrism => "A floating prism. Her shot bends around it, farther than seems fair.",
        CardId::EstelleMine => "A crystal seed sinks into the turf and fades. Step carefully.",
        // Estelle: Ice Queen
        CardId::EstelleFrigidBeam => "Cold light, a slow chill. A few breaths later, they're statues.",
        CardId::EstelleIceWarp => "She vanishes in a burst of frost and reappears in another.",
        CardId::EstelleFanOfIce => "Two fans of shards sweep the field. Somewhere, a rival shivers.",
        CardId::EstelleFrostLance => "One crystal thrust. Frozen things break the farthest.",
        // Estelle: Reign Archer
        CardId::EstelleMarkingShot => "A crystal arrow pins its mark. The rest is inevitable.",
        CardId::EstelleKnockbackBolts => "Twin bolts that know exactly whom she has chosen.",
        CardId::EstelleStunBolts => "Two bolts, two stops. Nothing moves until she allows it.",
        CardId::EstelleTrueShot => "\"Kneel.\" One shot crosses the arena through every mark she laid.",
        // Dubu: Master Chef
        CardId::DubuSpicySoondubu => "\"Careful, it's hot.\" It's supposed to be. Now so are your hits.",
        CardId::DubuSoupySoondubu => "A warm bowl, a light step. Dodging feels easy on a full stomach.",
        CardId::DubuWallOfTofu => "A wall of giant tofu blocks. Hungry teammates welcome to a bite.",
        CardId::DubuTofuSmash => "Whack, whack. Gentle Dubu, not-so-gentle paddle.",
        // Dubu: Iron Wall
        CardId::DubuIronStance => "One sumo stomp. The ground settles; Dubu doesn't budge.",
        CardId::DubuGrapple => "A big hug, held a little too long.",
        CardId::DubuHomerun => "He winds up, and up, and up. The crowd counts with him.",
        CardId::DubuTofuFortress => "Rock-hard tofu, not for eating. Even Dubu is sad about that.",
        // Dubu: Rolly Poly
        CardId::DubuRoll => "Curl up, tuck in, roll. Nobody expects a Goalie to be this round.",
        CardId::DubuButtBounce => "Up he goes. Everyone underneath has about a second to move.",
        CardId::DubuRollyUnstoppable => "\"Nobody hurts my friends.\" Nothing sticks to him now.",
        CardId::DubuPinball => "Wall, rival, wall, rival. Dubu laughs the whole way across.",
        // Generic Striker moves
        CardId::PowerStrike => "Plant your feet, swing through the Core. Fundamentals win points.",
        CardId::QuickDash => "Two quick steps and the gap is gone.",
        CardId::BodyCheck => "Shoulder down, all weight forward. Off the pitch you go.",
        CardId::Brace => "Breathe in, set your stance, let them come.",
        CardId::SnapPass => "No windup, no warning. Just the shot.",
        CardId::FocusUp => "The crowd fades. Heartbeat slows. The next hit is the one.",
        // Basic starter cards
        CardId::BasicSmack => "Simple, honest, and it still moves the Core.",
        CardId::BasicDash => "The burst every Striker learns in their first week.",
        CardId::BasicBlock => "Arms up. Take the hit. Stay on your feet.",
        // Coach tactics
        CardId::TacticalPress => "\"Push up, all of you. Make them play in their own half.\"",
        CardId::SecondWind => "\"Breathe. Drink. Back out there, you've got more in you.\"",
        CardId::CoachsOverdrive => "\"Everything you have, right now. We rest after.\"",
        CardId::ExploitOpening => "\"That one. Every time they touch the Core, you're there.\"",
        CardId::DefensiveFormation => "\"Box up. Nobody gets through, nobody gets a clean look.\"",
        CardId::PowerPlay => "\"Hit harder. Hit everything. Break that barrier.\"",
        CardId::CoachEmergencyBarrier => "\"Lock the goal. Whatever it takes, they don't score.\"",
        CardId::CoachTempoSurge => "\"Fresh hands, fresh legs. Speed it up.\"",
        CardId::CoachShutdownHex => "\"Shrink their star down to size. Make them a footnote.\"",
        CardId::CoachBreakaway => "\"Spin it forward and run. Don't look back.\"",
        // Duo combos
        CardId::DuoTwinBlitz => "Two Strikers, one heartbeat. They hit the field at the same moment.",
        CardId::DuoCrossfireVolley => "Two angles, one target. There's nowhere left to stand.",
        CardId::DuoFortressCounter => "Shields up together, then one shockwave clears the box.",
        // User-created moves have no authored flavor.
        CardId::Custom(_) => "",
        _ => os_core::strikers::expansion::card_index(id)
            .map(|(sid, _)| striker_tagline(sid))
            .unwrap_or_default(),
    }
}

/// Short coach line opening a club turn (index wraps). <= 80 chars.
pub fn coach_turn_intro(turn_idx: u32) -> &'static str {
    const LINES: [&str; 6] = [
        "New day in Ahten. Where do we put our hours?",
        "Coffee's hot, the clubhouse is open. Let's get to work.",
        "Sky-trams are running and so are we. What's first?",
        "Every hour counts. Pick something that wins us a match.",
        "Squad's stretching on the pitch. Time to make a call.",
        "Clarion's watching. Let's give them something to worry about.",
    ];
    LINES[(turn_idx as usize) % LINES.len()]
}

/// Coach line when all turns for the week are used and it's time to play. <= 80 chars.
pub fn coach_week_done(idx: u32) -> &'static str {
    const LINES: [&str; 3] = [
        "That's the week. Lace up, we've got a match to play.",
        "No more drills. Time to show Ahten what we built.",
        "Clipboard's full. Let's go win this one.",
    ];
    LINES[(idx as usize) % LINES.len()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    const CATS: [ClubEventCategory; 6] = [
        ClubEventCategory::StatTraining,
        ClubEventCategory::Relationship,
        ClubEventCategory::Credits,
        ClubEventCategory::StrikerCards,
        ClubEventCategory::CoachPlaybook,
        ClubEventCategory::StoryChain,
    ];

    fn check(s: &str, max: usize, what: &str) {
        let n = s.chars().count();
        assert!(n > 0, "{what}: empty");
        assert!(n <= max, "{what}: {n} > {max} chars: {s}");
        assert!(!s.contains('!'), "{what}: exclamation mark: {s}");
    }

    #[test]
    fn flavor_lengths_and_coverage() {
        for ev in ClubEventId::ALL {
            check(event_flavor(ev), 150, ev.name());
        }
        let mut seen = HashSet::new();
        for id in os_core::all_strikers() {
            check(striker_tagline(id), 70, "tagline");
            for cat in CATS {
                let line = striker_reaction(id, cat);
                check(line, 90, "reaction");
                assert!(seen.insert(line), "duplicate reaction: {line}");
            }
        }
        for cat in CATS {
            check(coach_reaction(cat), 90, "coach reaction");
        }
        for r in CoachRelicId::ALL {
            check(relic_flavor(r), 90, r.name());
        }
        for &c in CardId::ALL_BUILTINS {
            check(card_flavor(c), 90, &format!("{c:?}"));
        }
        for i in 0..6 {
            check(coach_turn_intro(i), 80, "turn intro");
        }
        for i in 0..3 {
            check(coach_week_done(i), 80, "week done");
        }
    }
}
