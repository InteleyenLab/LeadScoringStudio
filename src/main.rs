#[derive(Debug, PartialEq)]
enum Priority { High, Medium, Low }

struct LeadScore { total: u32, priority: Priority, next_action: &'static str }

fn calculate(company_fit: u32, engagement: u32, budget: u32, urgency: u32) -> LeadScore {
    let total = company_fit + engagement + budget + urgency;
    let (priority, next_action) = match total {
        90.. => (Priority::High, "Contact today and propose a meeting."),
        60..=89 => (Priority::Medium, "Nurture with a relevant case study."),
        _ => (Priority::Low, "Send educational content and monitor intent."),
    };
    LeadScore { total, priority, next_action }
}

fn main() {
    let score = calculate(30, 35, 25, 25);
    println!("Score: {} | Priority: {:?} | Next action: {}", score.total, score.priority, score.next_action);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prioritizes_high_intent_leads() {
        let score = calculate(30, 35, 25, 25);
        assert_eq!(score.total, 115);
        assert_eq!(score.priority, Priority::High);
    }
}