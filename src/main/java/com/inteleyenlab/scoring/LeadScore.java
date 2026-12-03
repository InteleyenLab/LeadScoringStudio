package com.inteleyenlab.scoring;

public record LeadScore(int total, String priority, String nextAction) {
    public static LeadScore calculate(int companyFit, int engagement, int budget, int urgency) {
        int total = companyFit + engagement + budget + urgency;
        String priority = total >= 90 ? "HIGH" : total >= 60 ? "MEDIUM" : "LOW";
        String nextAction = switch (priority) {
            case "HIGH" -> "Contact today and propose a meeting.";
            case "MEDIUM" -> "Nurture with a relevant case study.";
            default -> "Send educational content and monitor intent.";
        };
        return new LeadScore(total, priority, nextAction);
    }
}