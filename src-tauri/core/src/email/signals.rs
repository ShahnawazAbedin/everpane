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
}

macro_rules! re {
    ($name:ident, $p:expr) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new(concat!("(?i)", $p)).expect("valid pattern"));
    };
}
re!(QUOTE_START, r"^(on .{4,200}\bwrote:\s*$|-{2,}\s*(original|forwarded) message|_{10,}\s*$|from:\s.+@|sent from my )");
re!(NOT_ASK, r"\b(please (find|see|note|do not hesitate|don't hesitate|do not reply|don't reply|ignore|disregard)|feel free|if you (have any|need|would like|wish|no longer)|unsubscribe|let (me|us) know if you (have|need)|could you (believe|imagine)|thank you for (sending|sharing|providing|your))\b");
re!(ASK, r"\b((could|can|would|will) (you|u)( (please|kindly|also|both|perhaps|possibly))*\b|(please|kindly) (also )?(send|share|provide|submit|upload|attach|forward|complete|fill|sign|confirm|let (me|us|them) know|reply|respond|return|review|advise|check|choose|select|email|e-mail|give|tell|bring|register|apply|book|schedule|contact|call|update|pay)|(i|we)('d| would)? (need|require|request|like you to|appreciate it if you|be grateful if you|appreciate your)|(send|email|forward|give) (me|us) (your|the|a|an|any|some)\b|let (me|us) know (your|when|whether|what|which|by|if (you (can|could|are|will|would)|that|this|it|either|any of))|are you (available|free|able|interested|still interested)|(what|share|send|confirm) your availability|do you have (time|any time|a moment)|when (would|are|could|can|will) you|which (day|time|slot|date)|(is|are) (still )?(missing|outstanding)|you (need|are required|are asked|are requested) to)");
re!(SOFT_ASK, r"\b(look(ing)? forward to (hearing|your (reply|response|answer))|(await|awaiting) your (reply|response|answer))");
re!(ITEM_VERB, r"\b(send|share|provide|submit|upload|attach|forward|need|require|request|email|e-mail|missing|outstanding|return|sign|bring|include|supply|give)");
re!(PROMISE, r"\b(i|we)('ll| will| shall|'m going to| am going to| are going to| plan to| intend to)\s+(also |then |definitely |certainly |gladly |try to |be able to )?(\w+ly )?(send|share|get back|follow up|come back|let you know|reply|respond|forward|provide|contact|inform|notify|update you|review|submit|prepare|upload|check|write|be in touch|email|e-mail|keep you|finish|complete|introduce|confirm|return|look into|arrange|schedule|call you|give you|mail)");
re!(DEADLINE, r"\b(deadline|due (date|on|by|is)|is due|are due|no later than|closing date|closes? on|closes at|last (date|day) (to|for)|expires?|must be (received|submitted|completed))\b");
re!(BEFORE_DATE, r"\b(by|before|until|till|no later than|on or before)\s+(the\s+|end of\s+|close of business\s+|cob\s+|(mon|tues|wednes|thurs|fri|satur|sun)day,?\s+(the\s+)?)?$");
re!(SUBMIT, r"\b(submit|apply|application|register|registration|complete|upload|pay|enrol|enroll|proposal|abstract|paper|camera.ready|form)\b");
re!(MEETING, r"\b(meet|meeting|interview|video call|phone call|zoom|teams|google meet|skype|appointment|a call|the call|our call|call on|call at|session|a chat|seminar|discussion|viva|defen[cs]e|oral exam|webinar)\b");
re!(OFFERED_TIME, r"\b(are you (available|free)|would you be (available|free)|works? for you|suits? you|convenient for you|time slots?|propose)\b");
re!(HANDS_OVER, r"\b(attached|attaching|enclosed|please find|here (is|are) (my|the|a)|i('ve| have) (sent|uploaded|submitted|shared|attached)|as (requested|promised))");
re!(NO_REPLY, r"\b(no (reply|response|action) (is )?(needed|necessary|required)|do(n't| not) reply|automated (message|email|response)|automatically generated|unmonitored)");
re!(PLEASANTRY, r"\b(how are you|how is it going|how have you been|hope you|got it\?|right\?)");
re!(APPLIED, r"\b(application|applying|candidate|candidacy|candidature|position|role|vacancy|admission|programme|program|ph\.?d|scholarship|fellowship)\b");
re!(INTERVIEW, r"\b(invite you (to|for) (an? )?(\w+ ){0,3}interview|interview (invitation|with|on|at|for|is scheduled|slot)|like to (schedule|arrange|set up|invite you (to|for)) (an? )?(\w+ ){0,3}interview|available for an? (\w+ ){0,3}interview|shortlisted)");
re!(OFFER, r"\b((pleased|delighted|happy) to (offer|inform you that you have been (selected|accepted|admitted))|offer of (admission|employment)|(offer|admission) letter|you have been (accepted|admitted|selected)|congratulations.{0,80}(offer|accepted|admitted|selected|position))");
re!(REJECTION, r"\b(not (be )?(moving|proceed(ing)?|progressing) (forward|with)|(have |has )?not been (selected|successful|shortlisted)|unsuccessful|regret to inform|unable to offer|decided (not to|to (proceed|move forward) with other)|(position|role) has been filled|other candidates)");
re!(RECEIVED, r"\b((have |has been |successfully )?(received|submitted) (your )?(\w+ ){0,3}application|application (\w+ ){0,3}(has been|was) (\w+ )?(received|submitted)|thank(s| you) for (applying|your application|submitting))");

pub static ITEMS: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
    [
        (r"letters? of (recommendation|reference)|(recommendation|reference) letters?|act as (a |my )?(referee|reference)", "recommendation letter"),
        (r"cover letter", "cover letter"),
        (r"(motivation|personal) (letter|statement)|letter of motivation|statement of purpose|\bsop\b", "motivation letter"),
        (r"research (proposal|statement|plan)|project proposal", "research proposal"),
        (r"\bcv\b|\bc\.v\.|r[eé]sum[eé]|curriculum vitae", "CV"),
        (r"transcripts?|grade report|mark ?sheets?", "transcript"),
        (r"passport", "passport copy"),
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
        (r"\b(photo|photograph|headshot)\b", "photo"),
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
    let text = text.replace("\r\n", "\n").replace('\u{a0}', " ");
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

/// `sent` is the local day the message was sent: "tomorrow" counts from there.
pub fn extract(subject: &str, text: &str, sent: Date) -> Signals {
    let mut own = own_text(text);
    if own.len() > 40_000 { own = own.chars().take(40_000).collect(); }
    let mut s = Signals { hands_over: HANDS_OVER.is_match(&own), no_reply_needed: NO_REPLY.is_match(&own), ..Default::default() };
    let whole = format!("{subject}\n{own}");
    s.topics = TOPICS.iter().filter(|(r, _)| r.is_match(&whole)).map(|(_, n)| n.to_string()).collect();
    let applied = APPLIED.is_match(&whole);

    let mut all = sentences(&own);
    all.truncate(250);
    // The subject often holds the only mention of a deadline or interview.
    let subject_line = subject.trim_start_matches(|c: char| !c.is_alphanumeric());
    for (i, sentence) in std::iter::once(subject_line.to_string()).chain(all).enumerate() {
        let dates = find_dates(&sentence, sent);
        let found = |d: Option<&FoundDate>, item: Option<&str>, strong: bool| Found {
            sentence: clip(&sentence, 260), item: item.map(String::from), date: d.map(|d| d.date.clone()), time: d.and_then(|d| d.time.clone()), note: d.and_then(|d| d.note.clone()), strong,
        };
        let first = dates.first();
        for (r, item) in [(&INTERVIEW, "interview"), (&OFFER, "offer"), (&REJECTION, "rejection"), (&RECEIVED, "received")] {
            if applied && r.is_match(&sentence) && !s.updates.iter().any(|u| u.item.as_deref() == Some(item)) { s.updates.push(found(first, Some(item), false)); }
        }
        let limit = dates.iter().find(|d| BEFORE_DATE.is_match(&sentence[..d.start]));
        let strong = DEADLINE.is_match(&sentence);
        if i == 0 {
            if strong && first.is_some() { s.deadlines.push(found(first, None, true)); }
            continue;
        }
        let promise = PROMISE.is_match(&sentence);
        let ask = !promise && !NOT_ASK.is_match(&sentence) && ASK.is_match(&sentence);
        if promise { s.promises.push(found(first, None, false)); }
        if ask {
            let item = ITEMS.iter().find(|(r, _)| r.is_match(&sentence)).map(|(_, n)| *n).filter(|_| ITEM_VERB.is_match(&sentence) || sentence.to_lowercase().contains("referee"));
            s.asks.push(found(limit.or(first), item, false));
        }
        if !promise && (strong || (limit.is_some() && SUBMIT.is_match(&sentence))) {
            if let Some(d) = limit.or(first) { s.deadlines.push(found(Some(d), None, strong)); }
        } else if !promise && limit.is_none() && (MEETING.is_match(&sentence) || (OFFERED_TIME.is_match(&sentence) && dates.iter().any(|d| d.time.is_some()))) {
            // Several offered times are a choice, not an agreed meeting.
            if let Some(d) = dates.iter().find(|d| d.time.is_some()).or(first) { s.meetings.push(found(Some(d), Some(if sentence.to_lowercase().contains("interview") || s.updates.iter().any(|u| u.item.as_deref() == Some("interview")) { "interview" } else { "meeting" }), dates.len() == 1 && !sentence.ends_with('?'))); }
        }
        if s.question.is_none() && sentence.ends_with('?') && !PLEASANTRY.is_match(&sentence) { s.question = Some(clip(&sentence, 260)); }
        else if s.question.is_none() && SOFT_ASK.is_match(&sentence) { s.question = Some(clip(&sentence, 260)); }
    }
    // "Thank you for your application" only introduces the real news.
    if s.updates.iter().any(|u| u.item.as_deref() != Some("received")) { s.updates.retain(|u| u.item.as_deref() != Some("received")); }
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

    #[test]
    fn quoted_text_and_signatures_are_ignored() {
        let s = x("Thanks, attached.\n\nOn Mon, 28 Dec 2026 at 10:00, Ana Lee <ana@example.edu>\nwrote:\n> Could you send your CV?\n");
        assert!(s.asks.is_empty() && s.hands_over, "{s:?}");
        assert!(x("Done.\n-- \nPlease send mail to PO box 1").asks.is_empty());
        assert_eq!(sentences("Prof. Lee is here. Dr. Kim is\nnot, e.g. today. Next?").len(), 3);
        extract("", "????... !!! 🙂. É. ß?", "2026-12-29".parse().unwrap());
    }
}
