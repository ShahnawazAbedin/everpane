//! What a single message says: requests, promises, dates and topics.
//! Plain written rules, run on this computer. Nothing here uses the network.

use crate::dates::{find_dates, FoundDate};
use jiff::civil::Date;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Found {
    pub sentence: String,
    pub item: Option<String>,
    pub date: Option<String>,
    pub time: Option<String>,
    pub note: Option<String>,
    /// For deadlines: written as a deadline, not only "by Friday".
    pub strong: bool,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Signals {
    pub asks: Vec<Found>,
    pub promises: Vec<Found>,
    pub deadlines: Vec<Found>,
    pub meetings: Vec<Found>,
    pub question: Option<String>,
    pub updates: Vec<Found>, // item = interview | offer | rejection | received
    pub topics: Vec<String>,
    pub no_reply_needed: bool,
    pub hands_over: bool,
    /// A meeting was cancelled or moved, so an earlier day no longer counts.
    pub calls_off: bool,
    pub rules: u8,
}

/// Counts up when the rules change, so that recent mail can be looked at again.
pub const RULES: u8 = 2;

/// What people ask each other to do.
macro_rules! to_do {
    () => { r"send|share|provide|submit|upload|attach|forward|complete|fill|sign|confirm|let (me|us|them) know|reply|respond|revert|return|review|advise|check|choose|select|email|e-mail|give|tell|bring|register|apply|book|schedule|contact|call|update|pay|acknowledge|verify|arrange|prepare|finish|correct|revise|add|print|scan|get back|do the needful|make sure|ensure|remember|join|rsvp|collect|pick up|settle|clear|transfer|deposit|renew|look (at|into|over)|go through|(have|take) a look|attend|report to|include|proofread|approve|inform|follow up" };
}
macro_rules! re {
    ($name:ident, $p:expr) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new(concat!("(?i)", $p)).expect("valid pattern"));
    };
}
re!(QUOTE_START, r"^(on .{4,200}\bwrote:\s*$|-{2,}\s*(original|forwarded) message|_{10,}\s*$|from:\s.+@|sent from my )");
re!(NOT_ASK, r"\b(feel free|if you (have (any|a)|need|would like|wish|no longer|want|did not|didn't|are not|aren't)|unsubscribe|let (me|us) know if you (have|need)|(could|can|would) you (believe|imagine)|(for|in case of) (any |more |further )*(questions?|quer(y|ies)|information|info|details|assistance|help|support|doubts?|clarifications?)\b|(no|without any) (action|reply|response) (is )?(needed|required|necessary)|do you need to)\b");
// Polite openings. They ask for nothing, but the rest of the sentence may.
re!(POLITE, r"\b((please|pls|kindly) (find|see|note|be (advised|aware|informed)|accept|allow|enjoy|refer|keep this|do not|don't|ignore|disregard|check your (spam|junk))( hesitate)?|thank(s| you) (so much |very much |a lot )?for (sending|sharing|providing|your))\b");
re!(ASK, concat!(r"\b((could|can|would|will) (you|u)\b|(please|pls|plz|kindly) (also |then |just |do )?(", to_do!(), r")\b|(i|we)('d| would| will)? (still |also |urgently |just |only )?(need|require|request)( to (see|know|receive|hear|verify)| from you)? (your|you|the|a|an|two|three|proof|copies|some|when|whether|if|which)\b|(i|we)('d| would)? (like you to|(really |greatly |highly )?appreciate (it if you|your)|be (very |really |most )?(grateful|thankful|happy) if you)|would be (\w+ )?(great|helpful|good|nice|appreciated|lovely|wonderful|ideal) if you|wondering (if|whether) you|(would it be|is it) (possible|ok|okay|fine) (for you )?(to|if)|(make sure|be sure|remember|don't forget|do not forget) (to|you) (", to_do!(), r")\b|(may|could|can|might) i (please |kindly )?(ask|request|trouble|have|get)\b|(send|email|forward|give|tell) (me|us) (your|the|a|an|any|some)\b|(ping|text|message|call|ring) me\b|let (me|us) know (your|when|whether|what|which|by|how|if (you (can|could|are|will|would|agree|prefer)|that|this|it|either|any of|\w+day|\d))|are you (available|free|able|interested|still interested)|(what|share|send|confirm) your availability|do you have (time|any time|a moment)|when (would|are|could|can|will) you|which (day|time|slot|date)|(is|are) (still )?(missing|outstanding)|you (still |also |will |now )?((need|have) to|are (kindly )?(required|requested|asked|expected) to|must|should) (also |then |please |still )?(", to_do!(), r")\b|(action|response|reply|signature|confirmation) (is )?(required|needed|requested)\b)"));
// "Please see the attached form and return it": the second half asks.
re!(AND_DO, r"\band (please |kindly )?(return|send|sign|submit|complete|fill|confirm|reply|share|review|let (me|us) know)\b");
re!(WE_DO, r"\b(i|we|they|he|she) ");
// "Upload the slides by Friday" is a request also without a polite word.
re!(DO_IT, r"^[^a-z]*(submit|upload|complete|fill (in|out)|sign|return|pay|confirm|send|share|forward|provide|register|reply|respond|prepare|revise|finish|bring|book|review|update|check|email|collect)\b");
re!(SOFT_ASK, r"\b((look(ing)? forward|hop(e|ing)) to (hear(ing)? (back )?from you|hearing|receiving your|your (reply|response|answer|feedback|confirmation))|(await|awaiting|waiting (for|on)) your|waiting to hear)");
re!(ITEM_VERB, r"\b(re-?)?(send|share|provide|submit|upload|attach|forward|need|require|request|email|e-mail|missing|outstanding|return|sign|bring|include|supply|give|review|look|go through|proofread|complete|fill)");
re!(PROMISE, r"\b((i|we|our team|the team|my colleague|our office|someone( from \w+( \w+)?)?)('ll| will| shall|'m going to| am going to| are going to| plan to| intend to| hope to| expect to| aim to| should be able to)\s+(also |then |definitely |certainly |gladly |try to |be able to |soon |have to )?(\w+ly )?(send|share|get back|follow up|come back|let you know|reply|respond|revert|forward|provide|contact|inform|notify|update (you|the)|review|submit|prepare|upload|check|write|be in touch|get in touch|reach out|email|e-mail|keep you|finish|complete|introduce|confirm|return|look (into|at|over)|arrange|schedule|call you|give you|mail|sort|fix|process|issue|deliver|have (it|this|that|them) (ready|done))|let me (check|look|ask|see|find out|confirm|verify|discuss)\b.{0,60}\b(get back|let you know|come back|revert|update you)|(i|we)('ll| will) .{0,30}\band (get back|let you know|come back|revert|update you|send you))");
// The same without "I": "HR will contact you", "You will hear from us".
re!(PROMISE_OF, r"\b(will|shall) (then |also |soon |now |\w+ly )?(contact|call|phone|email|reach out to|notify|inform|get back to|get in touch with|update) you\b|\byou('ll| will| should| can expect to) (\w+ )?(hear (back )?from (us|me)|be (\w+ly )?(contacted|notified|informed))\b");
re!(DEADLINE, r"\b(deadline|due (date|on|by|is)|is due|are due|no(t)? later than|closing date|closes? on|closes at|last date|last day (to|for)|expir(es?|ing|y)|must be (received|submitted|completed|paid|returned)|you have until|valid (until|till|up ?to)|payable|cut.?off (date|time)|final date|(registrations?|applications?|enrol?l?ment|submissions?|nominations?|offer|admissions?|window|portal)( \w+){0,3} (ends?|closes?|will (end|close)))\b");
// Words that name the day right after them as the last one.
re!(DUE_DAY, r"\b(due|deadline|last date|closing date)\b\W*((on|by|is|at|the|has been|was|extended|to|until|till)\s+)*$");
re!(BEFORE_DATE, r"\b(by|before|until|till|no later than|not later than|on or before|up ?to)\s+(the\s+|end of\s+|end of day\s+|close of business\s+|(cob|eod|eob)\s+|(on\s+)?(mon|tues|wednes|thurs|fri|satur|sun)day,?\s+(the\s+)?)*$");
re!(TO_DATE, r"\b(to|until|till|for|is now|now)\s+(the\s+|on\s+)?$");
re!(MOVED, r"\b(moved|re-?scheduled|postponed|preponed|shifted|pushed|changed|extended|brought forward)\b");
re!(OFF, r"\b(cancell?ed|cancelling|canceling|called off|(will not|won't|not|no longer) (take|taking) place|(will not|won't) be held)\b");
re!(SUBMIT, r"\b(submit|submissions?|apply|applications?|register|registrations?|complete|upload|pay|payments?|enrol|enroll|enrol?lments?|proposal|abstract|paper|camera.ready|form|nominations?|renew)\b");
re!(MEETING, r"\b(meet|meeting|interview|video call|phone call|zoom|teams|google meet|skype|appointment|a call|the call|our call|call on|call at|session|a chat|seminar|discussion|viva|defen[cs]e|exams?|examination|webinar|orientation|workshop|rehearsal|ceremony|kick.?off|check.?up)\b");
// These count only together with a time.
re!(MEETING_AT, r"\b(catch(ing)? up|we (talk|speak)|see you|lunch|dinner|coffee|class|lecture|presentation|visit|event|party|sync|training|test|stand.?up|briefing|get.together)\b");
re!(INVITED, r"^(updated )?invitation( from an unknown sender)?:");
re!(EVENT_OFF, r"^cancell?ed( event)?:");
re!(OFFERED_TIME, r"\b((are|would|will) you (be )?(available|free)|works? (well )?(for|with) you|suits? you|convenient|(okay|ok|fine|good) (for|with) you|time slots?|propose|(does|would|is|will) .{0,60}\b(work|suit|ok|okay|fine|good)\b|(how|what) about|shall we)\b");
re!(HANDS_OVER, r"\b(attached|attaching|enclosed|(please|kindly) find|pfa|here (is|are) (my|the|a)|i('ve| have) (sent|uploaded|submitted|shared|attached)|as (requested|promised))");
re!(NO_REPLY, r"\b(no (reply|response|action) (is )?(needed|necessary|required)|do(n't| not) reply|automated (message|email|response)|automatically generated|unmonitored)");
re!(PLEASANTRY, r"\b(how are you|how is it going|how have you been|hope you|got it\?|right\?)|^(have|got|any|do you have|still have|more) (a |any |more |other |further )*(questions?|problems?|trouble|concerns?|feedback)\b|^(questions|problems)\?|^(need|want) (\w+ )?(help|assistance|support)|^(not you|wasn't you|didn't (request|make|sign|do|recogni[sz]e)|forgot|having trouble|can't see|trouble viewing|changed your mind|why (am i|did i|did you) (get|receiv))");
re!(APPLIED, r"\b(application|applying|candidate|candidacy|candidature|position|role|vacancy|admission|programme|program|ph\.?d|scholarship|fellowship)\b");
re!(INTERVIEW, r"\b(invit(e you|ation) (to|for) (an? |the |your )?(\w+ ){0,3}interview|interview (invitation|with|on|at|for|call|is scheduled|has been|slot|round)|(schedule|arrange|set up|invite you (to|for)) (an? |the |your )?(\w+ ){0,3}interview|available for an? (\w+ ){0,3}interview|(selected|invited|called) for (an? |the )?(\w+ ){0,3}interview|shortlisted|(move|moving|progress|advance)[ds]? (you )?(forward |on )?to the (next|second|third|final|technical|hr) (round|stage)|(next|final|technical|hr) (round|stage) (of|for|in) (the|our|your))");
// An interview that is over is no invitation.
re!(INTERVIEW_PAST, r"\b(how (was|did|were)|after (the|your|our)|thank(s| you) for|following|since|enjoyed)\b.{0,80}\binterview|\binterviewed\b");
re!(TEST, r"\b((online|coding|technical|aptitude|written|skills?|programming|entrance|screening) (assessment|test|challenge|exam(ination)?|exercise)|take.home (assignment|task|test|exercise|challenge)|hackerrank|codility|hackerearth|assessment link)\b");
re!(IN_REVIEW, r"\b((application|candidature|profile) (\w+ ){0,3}(is|has been) (\w+ )?((under|in|being) (review|process|consideration|evaluat|assess)|being (reviewed|processed|evaluated|considered)))");
re!(OFFER, r"\b((pleased|delighted|happy|glad|thrilled|excited) to (offer|(inform|let|tell|announce|share)( \w+){0,3} that (you (have been|are|were|will be)|your application (has been|was|is)) (\w+ )?(selected|accepted|admitted|approved|successful|awarded|chosen|hired))|offer of (admission|employment|a place)|(offer|admission|appointment) letter|you have been (\w+ly )?(accepted|admitted|selected|awarded|offered|hired|chosen)|application (has been|was|is) (\w+ly )?(accepted|approved|successful)|offer(ing)? you (a|the) (\w+ ){0,3}(place|position|role|seat|job|internship|scholarship)|congratulations\b.{0,80}\b(offer|accepted|admitted|selected|selection|admission|awarded))");
re!(REJECTION, r"\b(not (be )?(moving|move|proceed(ing)?|progress(ing)?|going|taking) (forward|ahead|with|your)|(have |has )?not been (selected|successful|shortlisted|accepted|approved)|(was|were|is|are) not (selected|successful|shortlisted|accepted|approved)|unsuccessful|regret to inform|(unable|not (be )?able) to (offer|accept|approve|select|consider|proceed|move)|cannot offer|decided (not to|to (proceed|move forward|go|pursue|continue)( ahead| forward)?( with)? (other|another|someone))|(position|role|vacancy) has (now |already |since )?been filled|other candidates|not be (considered|taken) further|application (has been|was|is) (rejected|declined|turned down)|no longer (being )?(considered|considering|under consideration))");
re!(RECEIVED, r"\b((have |has been |successfully )?(received|submitted) (your )?(\w+ ){0,3}application|application (\w+ ){0,3}(has been|was) (\w+ )?(received|submitted)|(received|receipt of) your application|thank(s| you) for (applying|your (application|interest in (the|our|this|joining))|submitting))");

pub static ITEMS: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
    [
        (r"letters? of (recommendation|reference)|(recommendation|reference) letters?|act as (a |my )?(referee|reference)", "recommendation letter"),
        (r"cover letter", "cover letter"),
        (r"(motivation|personal) (letter|statement)|letter of motivation|statement of purpose|\bsop\b", "motivation letter"),
        (r"research (proposal|statement|plan)|project proposal", "research proposal"),
        (r"\bcv\b|\bc\.v\.|r[eé]sum[eé]|curriculum vitae", "CV"),
        (r"transcripts?|grade report|mark ?sheets?", "transcript"),
        (r"passport", "passport copy"),
        (r"\b(id|identity) (card|proof)|proof of (identity|address|id)\b|\baa?dhaa?r\b|\bpan card\b|driving licen[cs]e", "ID proof"),
        (r"no objection certificate|\bnoc\b", "no objection certificate"),
        (r"(ielts|toefl|gre|language|english)( \w+)? (scores?|certificates?|results?|test)", "language certificate"),
        (r"(degree |diploma |academic )?certificates?|diploma", "certificate"),
        (r"(writing|code|work) samples?|portfolio", "work sample"),
        (r"(list of|your) publications?|publication list", "publication list"),
        (r"signed (\w+ ){0,2}(contract|agreement|form|letter|copy)|\bcontract\b|\bagreement\b", "signed document"),
        (r"(completed|application|registration|attached|enclosed|consent) form", "form"),
        (r"invoice|receipts?", "invoice"),
        (r"\bslides?\b|presentation file", "slides"),
        (r"\b(draft|manuscript|revised (paper|version))\b", "draft"),
        (r"\bdata ?sets?\b|\bsource code\b", "data or code"),
        (r"\bdocuments?\b|paperwork", "documents"),
        (r"\breport\b", "report"),
        (r"\b(photo|photograph|headshot)s?\b", "photo"),
    ].into_iter().map(|(p, n)| (Regex::new(&format!("(?i){p}")).expect("valid pattern"), n)).collect()
});

static TOPICS: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
    [
        (r"\b(prof(essor)?\.?|ph\.? ?d|doctora(l|te)|supervis(or|ion)|admissions?|graduate school|universit(y|ät|é)|faculty|scholarship|fellowship|thesis|postdoc|research group)\b", "academic"),
        (r"\b(recruit(er|ment|ing)|vacancy|hiring|job|your application for the (\w+ ){0,4}(role|position)|talent (team|acquisition)|human resources|career|employment|salary)\b", "job"),
        (r"\b(call for papers|\bcfp\b|conference|workshop|camera.ready|proceedings|peer review|reviewers?|journal|manuscript|co-?authors?|abstract submission|experiment|dataset)\b", "research"),
        (r"\b((recommendation|reference) letters?|letters? of (recommendation|reference)|referee)\b", "recommendation"),
    ].into_iter().map(|(p, n)| (Regex::new(&format!("(?i){p}")).expect("valid pattern"), n)).collect()
});

/// Removes quoted earlier messages and signatures, so old requests are not read twice.
pub fn own_text(text: &str) -> String {
    // Phones and Outlook write curved marks: "I\u{2019}ll" is the same word as "I'll".
    let text = text.replace("\r\n", "\n").replace(['\u{a0}', '\u{202f}'], " ").replace(['\u{2019}', '\u{2018}', '\u{2bc}'], "'");
    let lines: Vec<&str> = text.lines().collect();
    let mut out: Vec<&str> = vec![];
    for (i, l) in lines.iter().enumerate() {
        let t = l.trim_start();
        if *l == "-- " || *l == "--" { break; }
        if t.starts_with('>') { continue; }
        // "On Tue, Ana <a@b.c>" may wrap onto a second line ending in "wrote:".
        let joined = format!("{t} {}", lines.get(i + 1).map_or("", |n| n.trim()));
        if QUOTE_START.is_match(t) || (t.to_lowercase().starts_with("on ") && QUOTE_START.is_match(&joined)) { break; }
        out.push(l);
    }
    out.join("\n")
}

pub fn sentences(text: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut para = String::new();
    let mut flush = |para: &mut String| {
        let chars: Vec<char> = para.chars().collect();
        let mut start = 0;
        for i in 0..chars.len() {
            let end = i + 1 == chars.len();
            let stop = matches!(chars[i], '.' | '!' | '?') && chars.get(i + 1).is_none_or(|c| c.is_whitespace()) && !{
                let word: String = chars[start..i].iter().rev().take_while(|c| !c.is_whitespace()).collect::<Vec<_>>().into_iter().rev().collect();
                let next_lower = chars[i + 1..].iter().find(|c| !c.is_whitespace()).is_some_and(|c| c.is_lowercase());
                chars[i] == '.' && (next_lower || matches!(word.to_lowercase().trim_start_matches('('), "dr" | "prof" | "mr" | "mrs" | "ms" | "no" | "e.g" | "i.e" | "st" | "vs" | "approx" | "jan" | "feb" | "mar" | "apr" | "jun" | "jul" | "aug" | "sep" | "sept" | "oct" | "nov" | "dec") || word.len() == 1)
            };
            if stop || end {
                let s: String = chars[start..=i].iter().collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ");
                if s.chars().filter(|c| c.is_alphabetic()).count() > 2 { out.push(s); }
                start = i + 1;
            }
        }
        para.clear();
    };
    for l in text.lines() {
        let t = l.trim();
        let bullet = t.starts_with(['-', '*', '•', '–']) || t.split_once(['.', ')']).is_some_and(|(n, _)| n.len() <= 2 && n.parse::<u8>().is_ok());
        if t.is_empty() || bullet { flush(&mut para); }
        if !t.is_empty() {
            // A short line such as "Dear Ana," stands alone.
            let short = para.is_empty() && t.len() < 40 && t.ends_with(',');
            para.push_str(t);
            para.push(' ');
            if short { flush(&mut para); }
        }
    }
    flush(&mut para);
    out
}

pub fn clip(s: &str, max: usize) -> String {
    if s.chars().count() <= max { s.to_string() } else { s.chars().take(max - 1).collect::<String>().trim_end().to_string() + "…" }
}

/// Whether the sentence names this day as the last one: "by Friday", "due 5 May", "within a week".
fn last_day(sentence: &str, d: &FoundDate) -> bool {
    let (before, at) = (&sentence[..d.start], sentence[d.start..].to_lowercase());
    BEFORE_DATE.is_match(before) || DUE_DAY.is_match(before) || at.starts_with("within")
}

re!(NOTHING, r"\b(no|without any) (further |other )?(action|reply|response|steps?) (is |are )?(needed|required|necessary)|(do not|don't) (need|have) to (do|take|reply|respond|send) (anything|any|to this)|nothing (to do|is required|is needed)( (for|from) you)?\b|there is nothing (more )?(you|for you)");
/// Whether a sentence says that nothing has to be done.
pub fn nothing_to_do(sentence: &str) -> bool { NOTHING.is_match(&sentence.replace('\u{2019}', "'")) }

/// The day a sentence is about: one after "by" or "before" first, otherwise the first one.
pub fn due_in(sentence: &str, sent: Date) -> Option<FoundDate> {
    let mut all = find_dates(sentence, sent);
    let at = all.iter().position(|d| last_day(sentence, d)).unwrap_or(0);
    (at < all.len()).then(|| all.swap_remove(at))
}

/// `sent` is the local day the message was sent: "tomorrow" counts from there.
pub fn extract(subject: &str, text: &str, sent: Date) -> Signals {
    let mut own = own_text(text);
    if own.len() > 40_000 { own = own.chars().take(40_000).collect(); }
    let mut s = Signals { rules: RULES, hands_over: HANDS_OVER.is_match(&own), no_reply_needed: NO_REPLY.is_match(&own), ..Default::default() };
    let whole = format!("{subject}\n{own}");
    s.topics = TOPICS.iter().filter(|(r, _)| r.is_match(&whole)).map(|(_, n)| n.to_string()).collect();
    let applied = APPLIED.is_match(&whole);

    let mut all = sentences(&own);
    all.truncate(250);
    // The subject often holds the only mention of a deadline or interview.
    let subject_line = subject.trim_start_matches(|c: char| !c.is_alphanumeric()).replace('\u{2019}', "'");
    if EVENT_OFF.is_match(&subject_line) { s.calls_off = true; }
    for (i, sentence) in std::iter::once(subject_line).chain(all).enumerate() {
        let dates = find_dates(&sentence, sent);
        let found = |d: Option<&FoundDate>, item: Option<&str>, strong: bool| Found {
            sentence: clip(&sentence, 260), item: item.map(String::from), date: d.map(|d| d.date.clone()), time: d.and_then(|d| d.time.clone()), note: d.and_then(|d| d.note.clone()), strong,
        };
        let first = dates.first();
        let limit = dates.iter().find(|d| last_day(&sentence, d));
        let strong = DEADLINE.is_match(&sentence) || dates.iter().any(|d| DUE_DAY.is_match(&sentence[..d.start]));
        let promise = PROMISE.is_match(&sentence) || (!sentence.ends_with('?') && PROMISE_OF.is_match(&sentence));
        let ask = !promise && !NOT_ASK.is_match(&sentence) && (ASK.is_match(&POLITE.replace_all(&sentence, " ")) || (POLITE.is_match(&sentence) && AND_DO.is_match(&sentence) && !WE_DO.is_match(&sentence)) || (limit.is_some() && DO_IT.is_match(&sentence)));
        if applied {
            let no = REJECTION.is_match(&sentence);
            let interview = !no && INTERVIEW.is_match(&sentence) && !INTERVIEW_PAST.is_match(&sentence);
            // Someone who asks for the offer letter does not make an offer.
            let offer = !no && !interview && !ask && OFFER.is_match(&sentence);
            for (yes, item) in [(interview, "interview"), (offer, "offer"), (no, "rejection"), (TEST.is_match(&sentence), "test"), (RECEIVED.is_match(&sentence), "received"), (IN_REVIEW.is_match(&sentence), "review")] {
                if yes && !s.updates.iter().any(|u| u.item.as_deref() == Some(item)) { s.updates.push(found(first, Some(item), false)); }
            }
        }
        // "Moved from Monday to Wednesday": the new day counts, and an earlier one no longer does.
        let moved = if MOVED.is_match(&sentence) { dates.iter().rev().find(|d| TO_DATE.is_match(&sentence[..d.start])) } else { None };
        let off = OFF.is_match(&sentence);
        if (off || MOVED.is_match(&sentence)) && (MEETING.is_match(&sentence) || MEETING_AT.is_match(&sentence)) { s.calls_off = true; }
        if i == 0 {
            if strong && first.is_some() { s.deadlines.push(found(moved.or(limit).or(first), None, true)); }
            else if INVITED.is_match(&sentence) && first.is_some() { s.meetings.push(found(first, Some("meeting"), true)); }
            continue;
        }
        if promise { s.promises.push(found(first, None, false)); }
        if ask {
            let item = ITEMS.iter().find(|(r, _)| r.is_match(&sentence)).map(|(_, n)| *n).filter(|_| ITEM_VERB.is_match(&sentence) || sentence.to_lowercase().contains("referee"));
            s.asks.push(found(limit.or(first), item, limit.is_some()));
        }
        if off || (!strong && limit.is_none() && INTERVIEW_PAST.is_match(&sentence)) { /* what was called off or is over is no plan */ }
        else if !promise && (strong || (limit.is_some() && SUBMIT.is_match(&sentence))) {
            if let Some(d) = moved.or(limit).or(first) { s.deadlines.push(found(Some(d), None, strong)); }
        } else if !promise && (limit.is_none() || moved.is_some()) && (MEETING.is_match(&sentence) || ((OFFERED_TIME.is_match(&sentence) || MEETING_AT.is_match(&sentence)) && dates.iter().any(|d| d.time.is_some()))) {
            // Several offered times are a choice, not an agreed meeting.
            if let Some(d) = moved.or(dates.iter().find(|d| d.time.is_some())).or(first) { s.meetings.push(found(Some(d), Some(if sentence.to_lowercase().contains("interview") || s.updates.iter().any(|u| u.item.as_deref() == Some("interview")) { "interview" } else { "meeting" }), (dates.len() == 1 || moved.is_some()) && !sentence.ends_with('?'))); }
        }
        if s.question.is_none() && sentence.ends_with('?') && !PLEASANTRY.is_match(&sentence) { s.question = Some(clip(&sentence, 260)); }
        else if s.question.is_none() && SOFT_ASK.is_match(&sentence) { s.question = Some(clip(&sentence, 260)); }
    }
    // "Thank you for your application" only introduces the real news.
    for small in ["received", "review"] { if s.updates.iter().any(|u| u.item.as_deref() != Some(small)) { s.updates.retain(|u| u.item.as_deref() != Some(small)); } }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    fn x(t: &str) -> Signals { extract("Hello", t, "2026-12-29".parse().unwrap()) }

    #[test]
    fn requests() {
        for (t, item) in [
            ("Dear Sam,\nCould you please send me your CV?", Some("CV")), ("Please upload your official transcripts by 10 January.", Some("transcript")),
            ("We require two letters of recommendation.", Some("recommendation letter")), ("Your cover letter is still missing.", Some("cover letter")),
            ("Please let us know your availability next week.", None), ("Are you available for a short call?", None), ("Can you confirm that this works?", None),
        ] {
            let s = x(t);
            assert_eq!((s.asks.len(), s.asks.first().and_then(|a| a.item.as_deref())), (1, item), "{t}: {s:?}");
        }
        assert_eq!(x("Please upload your official transcripts by 10 January.").asks[0].date.as_deref(), Some("2027-01-10"));
    }

    #[test]
    fn ordinary_sentences_are_not_requests() {
        for t in ["Thank you for sending your CV.", "Please find attached the report.", "Please do not hesitate to contact me.", "If you have any questions, please ask.",
                  "I have sent the transcript.", "We will send you the report.", "Please note that the office is closed.", "Hope you are well. Happy new year!"] {
            assert!(x(t).asks.is_empty(), "{t}: {:?}", x(t).asks);
        }
    }

    #[test]
    fn promises_deadlines_and_meetings() {
        let s = x("I will send the dataset next week.");
        assert_eq!((s.promises.len(), s.deadlines.len()), (1, 0));
        assert!(s.promises[0].date.is_some() && s.promises[0].note.is_some());
        assert!(x("Will you send it?").promises.is_empty());
        let s = x("The application deadline is 15 January 2027 at 23:59.");
        assert_eq!((s.deadlines[0].date.as_deref(), s.deadlines[0].time.as_deref()), (Some("2027-01-15"), Some("23:59")));
        assert_eq!(x("Please submit your abstract by 3 February 2027.").deadlines.len(), 1);
        assert!(x("The deadline is approaching.").deadlines.is_empty(), "no date is ever made up");
        let s = x("Let us meet on 7 January at 14:00 in room 3.");
        assert_eq!((s.meetings[0].date.as_deref(), s.meetings[0].time.as_deref()), (Some("2027-01-07"), Some("14:00")));
        assert!(x("We met last year in Kyoto.").meetings.is_empty());
    }

    #[test]
    fn application_updates() {
        for (t, item) in [("Thank you for applying for the PhD position.", "received"), ("We regret to inform you that your application was not successful.", "rejection"),
                          ("We would like to invite you to an online interview for the position.", "interview"), ("We are pleased to offer you admission to the PhD program.", "offer")] {
            assert!(x(t).updates.iter().any(|u| u.item.as_deref() == Some(item)), "{t}: {:?}", x(t).updates);
        }
        assert!(x("I read an interview with a singer.").updates.is_empty());
    }

    /// What was found, in short: asks with their item and day, promises, last days (! if it
    /// is called one), meetings, news about an application, q for an open question.
    fn short(s: &Signals) -> String {
        let day = |f: &Found| f.date.as_ref().map(|d| format!("@{}{}", &d[2..], f.time.as_ref().map(|t| format!("T{t}")).unwrap_or_default())).unwrap_or_default();
        let mut v: Vec<String> = vec![];
        for a in &s.asks { v.push(format!("ask{}{}", a.item.as_ref().map(|i| format!(":{i}")).unwrap_or_default(), day(a))); }
        for p in &s.promises { v.push(format!("promise{}", day(p))); }
        for d in &s.deadlines { v.push(format!("due{}{}", day(d), if d.strong { "!" } else { "" })); }
        for m in &s.meetings { v.push(format!("{}{}", m.item.as_deref().unwrap_or(""), day(m))); }
        for u in &s.updates { v.push(format!("news:{}", u.item.as_deref().unwrap_or(""))); }
        if s.asks.is_empty() && s.question.is_some() { v.push("q".into()); }
        if s.calls_off { v.push("off".into()); }
        v.join(" ")
    }

    /// Sentences as people really write them. All of them are invented.
    #[test]
    fn everyday_mail_is_understood() {
        let all = [
            // Requests in many forms.
            ("Kindly share your updated resume at the earliest.", "ask:CV"), ("Can you pls send the signed offer letter by Monday?", "ask:signed document@27-01-04"),
            ("We still need your degree certificate.", "ask:certificate"), ("It would be great if you could look at the attached draft before Thursday.", "ask:draft@26-12-31"),
            ("I was wondering if you had time to review my chapter.", "ask"), ("Would you mind forwarding the invoice?", "ask:invoice"), ("Make sure to bring your passport.", "ask:passport copy"),
            ("You need to complete the online registration by 5 January.", "ask@27-01-05 due@27-01-05"), ("You are required to submit the form within 7 days.", "ask@27-01-05 due@27-01-05"),
            ("Don\u{2019}t forget to upload the slides before the talk.", "ask:slides"), ("Remember to pay the tuition fee by 15 Jan.", "ask@27-01-15 due@27-01-15"), ("Please reply by EOD tomorrow.", "ask@26-12-30"),
            ("Let me know what you think.", "ask"), ("Let me know if Tuesday works for you.", "ask@27-01-05"), ("Could I ask you to fill in the questionnaire?", "ask"), ("May I have your phone number?", "ask"),
            ("Kindly do the needful.", "ask"), ("Please revert with your comments.", "ask"), ("Upload the final report by Friday.", "ask:report@27-01-01 due@27-01-01"), ("Kindly submit your documents on or before 05-01-2027.", "ask:documents@27-01-05 due@27-01-05"),
            ("Please see the attached form and return it by Friday.", "ask:form@27-01-01 due@27-01-01"), ("Thank you for your message, could you also send your transcript?", "ask:transcript"), ("Please send a copy of your ID card.", "ask:ID proof"),
            ("Is it possible to get an extension?", "ask"), ("Your signature is required.", "ask"), ("I\u{2019}d appreciate it if you could call me.", "ask"),
            // Open questions.
            ("Any update on this?", "q"), ("Did you get my last mail?", "q"), ("Thoughts?", "q"), ("Do you have a copy of the lease?", "q"), ("We are waiting for your confirmation.", "q"), ("Looking forward to hearing from you.", "q"),
            // Nothing to do.
            ("Can you believe it is already December?", "q"), ("We need to hire more people this year.", ""), ("For any queries, please contact the front desk.", ""), ("If you need anything, please call us.", ""), ("Please be advised that the library is closed on Friday.", ""),
            ("Kindly find the attached invoice.", ""), ("Please accept my apologies for the delay.", ""), ("Please allow 3 to 5 days for delivery.", ""), ("Your order has been shipped.", ""), ("Please keep this email for your records.", ""), ("You don\u{2019}t need to do anything.", ""),
            ("Have a question?", ""), ("Need help?", ""), ("No action is required from your side.", ""), ("Didn\u{2019}t request this change?", ""), ("Please check your spam folder.", ""), ("We had a great time at the workshop.", ""), ("Thank you for your quick reply.", ""),
            // Promises.
            ("I\u{2019}ll get back to you by Friday.", "promise@27-01-01"), ("We\u{2019}ll keep you posted.", "promise"), ("You will hear from us within two weeks.", "promise@27-01-12"), ("Our team will contact you shortly.", "promise"),
            ("Someone from HR will call you tomorrow.", "promise@26-12-30"), ("Let me check with my manager and get back to you.", "promise"), ("I hope to send you the draft next week.", "promise@27-01-08"), ("We will be closed on Monday.", ""), ("I will not be able to send it.", ""),
            // Last days.
            ("Applications close on 31 January 2027.", "due@27-01-31!"), ("The last date to apply is 10 Jan 2027.", "due@27-01-10!"), ("Payment is due 5 January.", "due@27-01-05!"), ("Your invoice of 49.90 EUR is payable by 12 January 2027.", "due@27-01-12!"),
            ("Rent for January is due on the 5th.", "due@27-01-05!"), ("Submissions will be accepted until midnight on 14 February.", "due@27-02-14T23:59"), ("You have until Friday to respond.", "due@27-01-01!"), ("Registration ends on 20 January.", "due@27-01-20!"),
            ("The deadline has been extended from 10 January to 20 January 2027.", "due@27-01-20!"), ("Deadline: 15/01/2027, 5 pm", "due@27-01-15T17:00!"), ("Your passport expires on 3 March 2027.", "due@27-03-03!"), ("The course ends on 20 January.", ""),
            // Meetings, also moved and cancelled ones.
            ("Let\u{2019}s catch up on Thursday at 4 pm.", "meeting@26-12-31T16:00"), ("Your appointment with Dr. Sen is on 4 January at 9:15.", "meeting@27-01-04T09:15"), ("Does 3 pm tomorrow work?", "meeting@26-12-30T15:00 q"),
            ("Shall we meet on Thursday at 3 pm?", "meeting@26-12-31T15:00 q"), ("Is 10:30 on Monday okay for you?", "meeting@27-01-04T10:30 q"), ("The exam is on 8 January at 9:00.", "meeting@27-01-08T09:00"), ("Orientation starts on 6 January, 11:00.", "meeting@27-01-06T11:00"),
            ("The meeting on Friday is cancelled.", "off"), ("The meeting has been moved from Monday to Wednesday at 3 pm.", "meeting@26-12-30T15:00 off"), ("The interview was postponed until 14 January.", "interview@27-01-14 off"), ("The meeting is postponed until further notice.", "off"),
        ];
        let wrong: Vec<String> = all.iter().filter_map(|(t, want)| { let s = x(t); let got = short(&s); (got != *want).then(|| format!("{t}\n     want {want:?}\n     got  {got:?}")) }).collect();
        assert!(wrong.is_empty(), "{} of {}:\n{}", wrong.len(), all.len(), wrong.join("\n"));
    }

    /// Written after the rules, to see how they do with sentences they were not made for.
    #[test]
    fn mail_the_rules_were_not_made_for() {
        let all = [
            ("Hi Sam, can you resend the marksheet? The scan is blurry.", "ask:transcript"), ("Kindly confirm your attendance by tomorrow evening.", "ask@26-12-30"), ("We request you to submit the hard copy at the office.", "ask"),
            ("Your fee receipt is still outstanding.", "ask:invoice"), ("Please fill in the attached consent form and send it back.", "ask:form"), ("Would Thursday at 11:30 suit you?", "meeting@26-12-31T11:30 q"),
            ("I need your approval before I can order the parts.", "ask"), ("Please bring two photos and your admit card.", "ask:photo"), ("Can we talk tomorrow at 6 pm?", "meeting@26-12-30T18:00 q"), ("What do you think about the new design?", "q"),
            ("Should I book the tickets for Saturday?", "q"), ("Ping me when you are free.", "ask"), ("Please find my CV attached.", ""), ("Hope you had a good Christmas!", ""), ("Thanks a lot for your help yesterday.", ""),
            ("Your password was changed on 28 December.", ""), ("Your verification code is 482913.", ""), ("You are receiving this because you signed up.", ""), ("The library will be closed from 1 January to 3 January.", ""), ("See you on Monday!", ""),
            ("I will share the recording once it is uploaded.", "promise"), ("We'll revert by Thursday.", "promise@26-12-31"), ("My colleague will get in touch with you next week.", "promise@27-01-08"), ("I'll definitely finish my part by Sunday.", "promise@27-01-03"),
            ("Abstracts are due January 15.", "due@27-01-15!"), ("Last date for fee payment is 10-01-2027.", "due@27-01-10!"), ("The offer is valid until 6 January 2027.", "due@27-01-06!"), ("Bookings close on 4 January at noon.", "due@27-01-04T12:00!"),
            ("Please pay the hostel dues before 5th January.", "ask@27-01-05 due@27-01-05"), ("Early bird tickets are available until 9 January.", ""), ("Submit assignment 2 by 11:59 pm on 6 January.", "ask@27-01-06T23:59 due@27-01-06T23:59"),
            ("The seminar is on 7 January at 4 pm in Hall B.", "meeting@27-01-07T16:00"), ("Our call is moved to 5 January at 10 am.", "meeting@27-01-05T10:00 off"), ("Tomorrow's class is cancelled.", "off"), ("Practical exam: 11 January, 9:30 am, Lab 2.", "meeting@27-01-11T09:30"),
            ("Can you make it on Friday at 14:00?", "ask@27-01-01T14:00"), ("The dentist can see you on 8 January at 15:45.", "meeting@27-01-08T15:45"), ("Dinner at our place on Saturday at 7 pm?", "meeting@27-01-02T19:00 q"),
            ("I haven't received the refund yet, please look into it.", "ask"), ("Could someone from your team explain the invoice?", "q"),
        ];
        let wrong: Vec<String> = all.iter().filter_map(|(t, want)| { let s = x(t); let got = short(&s); (got != *want).then(|| format!("{t}\n     want {want:?}\n     got  {got:?}")) }).collect();
        assert!(wrong.is_empty(), "{} of {}:\n{}", wrong.len(), all.len(), wrong.join("\n"));
    }

    #[test]
    fn news_about_applications_is_told_apart() {
        let all = [
            ("Unfortunately, we will not be able to offer you a place this year.", "news:rejection"), ("Your application was not selected.", "news:rejection"), ("We have decided to move forward with other candidates.", "news:rejection"),
            ("Thank you for taking the time for the interview with our team. Unfortunately we are not moving forward with your application.", "news:rejection"), ("Unfortunately, your application does not contain a cover letter.", ""),
            ("You have been selected for an interview on 8 January at 11:00.", "interview@27-01-08T11:00 news:interview"), ("We would like to move you to the next round.", "news:interview"), ("Following your interview on Monday, we are pleased to offer you the position.", "news:offer"),
            ("Please complete the online assessment by 4 January.", "ask@27-01-04 due@27-01-04 news:test"), ("Your application is under review.", "news:review"), ("We have received your application and it is currently being reviewed.", "news:review"),
            ("We are happy to inform you that your application has been approved.", "news:offer"), ("Congratulations! You have been awarded the scholarship.", "news:offer"), ("Congratulations on your new position!", ""), ("Please send us your signed offer letter.", "ask:signed document"),
            ("How did your interview for the scholarship go?", "q"),
        ];
        let wrong: Vec<String> = all.iter().filter_map(|(t, want)| { let s = extract("Your application for the PhD position", t, "2026-12-29".parse().unwrap()); let got = short(&s); (got != *want).then(|| format!("{t}\n     want {want:?}\n     got  {got:?}")) }).collect();
        assert!(wrong.is_empty(), "{} of {}:\n{}", wrong.len(), all.len(), wrong.join("\n"));
    }

    #[test]
    fn subjects_and_calendar_invitations_count_too() {
        let s = |subject: &str| short(&extract(subject, "Hi", "2026-12-29".parse().unwrap()));
        for (t, want) in [("Reminder: Assignment 3 due 8 January", "due@27-01-08!"), ("Invitation: Project sync @ Thu 7 Jan 2027 10:30am - 11am (IST)", "meeting@27-01-07T10:30"), ("Updated invitation: Review @ Fri Jan 8, 2027 2pm", "meeting@27-01-08T14:00"),
                          ("Canceled event: Project sync @ Thu 7 Jan 2027 10:30am", "off"), ("Accepted: Project sync @ Thu 7 Jan 2027 10:30am", ""), ("Your ticket for 7 January", "")] { assert_eq!(s(t), want, "{t}"); }
    }

    #[test]
    fn quoted_text_and_signatures_are_ignored() {
        let s = x("Thanks, attached.\n\nOn Mon, 28 Dec 2026 at 10:00, Ana Lee <ana@example.edu>\nwrote:\n> Could you send your CV?\n");
        assert!(s.asks.is_empty() && s.hands_over, "{s:?}");
        assert!(x("Done.\n-- \nPlease send mail to PO box 1").asks.is_empty());
        assert_eq!(sentences("Prof. Lee is here. Dr. Kim is\nnot, e.g. today. Next?").len(), 3);
        extract("", "????... !!! 🙂. É. ß?", "2026-12-29".parse().unwrap());
    }
}
