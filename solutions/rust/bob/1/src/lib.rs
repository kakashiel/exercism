const SURE: &str = "Sure.";
const WHOA_CHILL_OUT: &str = "Whoa, chill out!";
const CALM_DOWN: &str = "Calm down, I know what I'm doing!";
const FINE_BE_THAT_WAY: &str = "Fine. Be that way!";
const WHATEVER: &str = "Whatever.";

pub fn reply(message: &str) -> &str {
    let message_uppercase = message.to_uppercase();
    let is_uppercase: bool = message_uppercase == message && message.chars().any(|f| f.is_alphabetic());
    let is_question = message.trim().ends_with("?");
    if message.trim().is_empty() {
        return FINE_BE_THAT_WAY;
    }
    if is_question && is_uppercase {
        return CALM_DOWN;
    }
    if is_question {
        return SURE;
    }
    if is_uppercase {
        return WHOA_CHILL_OUT;
    }
    WHATEVER
}
