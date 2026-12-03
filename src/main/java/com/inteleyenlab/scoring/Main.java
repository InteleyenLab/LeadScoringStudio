package com.inteleyenlab.scoring;

public final class Main {
    public static void main(String[] args) {
        var score = LeadScore.calculate(30, 35, 25, 25);
        System.out.printf("Score: %d | Priority: %s | Next action: %s%n", score.total(), score.priority(), score.nextAction());
    }
}