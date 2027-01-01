//! The children on a return.
//!
//! These come from Steps 1 to 4 of "Who Qualifies as Your Dependent" in the instructions for Form
//! 1040. A child, grandchild, niece, nephew, brother or sister who lived with them for more than half of the
//! year is supported, and so are some relatives (Step 4). One question for each kind finds everything else that could change the answer.

use crate::engine::{Date, Dependent, Fact, Household, ListInfo, Money, Scope, choice, facts};

facts! {
    facts.dependents, scope = Household {
        /// Whether every dependent is listed.
        #[ask("Have you listed every child or other person who might be your dependent?")]
        complete: bool,
    }
}

pub const DEPENDENTS: &[ListInfo] = &[ListInfo {
    scope: Scope::Dependent,
    complete: dependents::Complete::KEY,
    belongs_to: None,
    about: "A child or another person who might be a dependent.",
    paper: &[],
}];

choice! {
    /// How they are related to the people on the return. An adopted child is a son or daughter.
    #[ask("How is this person related to you?", "An adopted child is your son or daughter, and so is a child placed with you to be adopted. If you file jointly, they can be your spouse’s child or relative instead. A foster child counts as one only if an agency or a court placed them with you. A stepchild’s child is your grandchild. A niece or nephew is the child of your brother, sister, half brother or half sister. A stepparent, foster parent, step-grandparent, stepbrother, stepsister or great-grandchild is someone else.")]
    facts.dependent.relationship, scope = Dependent {
        Son, Daughter, Stepson, Stepdaughter, FosterChild, Parent, ParentInLaw, Grandparent, Brother,
        Sister, Grandchild, Niece, Nephew, Other,
    }
}

facts! {
    facts.dependent, scope = Dependent {
        /// The first name. It only goes on the forms.
        #[ask("What is this person’s first name, as on their Social Security card?")]
        first_name: String,
        /// The last name. It only goes on the forms.
        #[ask("What is this person’s last name, as on their Social Security card?")]
        last_name: String,
        /// The Social Security number. It only goes on the forms.
        #[ask("What is this person’s Social Security number?", "If they have an ITIN instead, enter that.")]
        social_security_number: String,
        /// The date of birth.
        #[ask("When was this person born?")]
        birth_date: Date,
        /// Whether they lived with the filer all year.
        // Temporary absences count as time at home. A child who was born, or was placed for adoption
        // or foster care, during the year only has to live there from then on.
        #[ask("Did this child live with you in the US all year?", "Count time away at school, on vacation, in the hospital or in military service as time at home. If they were born this year, or placed with you this year by an agency or a court or to be adopted, say yes if they lived with you from then on. If they died this year, say yes if they lived with you until then. If they moved in during the year for any other reason, say no.")]
        lived_with_you_all_year: bool,
        /// Whether anything unusual could change who may claim them, or for what.
        // A child who died this year counts as usual, but never reached a birthday after that, and we only look at
        // the year of birth. These are the ages that matter to a rule about a child.
        #[ask("Does any of these apply to this child?", "More than half of their living costs were paid with their own money, which includes Social Security that they got, such as survivor benefits. They were married at the end of the year, or when they died. They died this year, and would have turned 4, 13, 17, 19 or 24 later in the year. They don’t have a Social Security number that was issued before this return is due (including any extension), aren’t younger than you or your spouse (unless they were permanently and totally disabled), or weren’t a US citizen, US national or US resident. Or a parent who isn’t filing this return with you lived with you at any time in the year, or had them for more than half of the year. Count time when that parent was only away for a while, such as in the hospital, in military service or for work, as time with them. Or someone else is going to claim them this year, or you signed Form 8332, or a divorce decree or an agreement lets someone else claim them.")]
        special: bool,
        /// Whether the only unusual thing is that the filer let the other parent claim their own child.
        // Publication 501, Children of divorced or separated parents (or parents who live apart).
        #[ask("Is that only because you signed Form 8332, or a similar statement, so that this child’s other parent can claim them this year?", "You can still get some benefits for the child, such as head of household. Say yes only if nothing else on that list applies, apart from the other parent claiming them because you signed. It’s fine if a divorce decree or an agreement says so too, as long as you signed. Also, the child must have spent more nights with you than with their other parent, or the same number and your adjusted gross income was higher; you and the other parent must be divorced, legally separated, separated under a written agreement or have lived apart for all of the last 6 months of the year; and the two of you must have paid more than half of what the child’s support cost, counting what a parent’s new spouse paid. Say no if the child died this year or became independent of their parents under state law, if you took back what you signed for this year, or if only a divorce decree or an agreement lets them claim the child. If you file jointly, this can be about your spouse and the child’s other parent.")]
        only_signed_release: bool,
        /// Whether someone else has the better claim to a child. Doesn't matter for someone's own son or
        /// daughter, or for a stepchild on a joint return.
        // Publication 501, Tiebreaker rules: when no parent can claim a child, the person with the highest
        // AGI can. A stepparent or foster parent isn't a parent there. `special` finds a parent who lived
        // there. A proposed regulation, 1.152-2(g)(2) (82 FR 6370), counts all the income on a joint return.
        #[ask("Did this child also live for more than half of the year with another relative, in your home or somewhere else, who had as much income as you or more?", "For example their grandparent, stepparent, aunt, uncle or grown brother or sister. If the child was born or died this year, count only the time they were alive. Compare adjusted gross income, which is on Form 1040. For anyone who files jointly, you or them, count both spouses’ income together. Your spouse isn’t another relative if you file jointly.")]
        relative_with_more_income: bool,
        /// What was paid to look after them. Only matters for someone who was under 13 for part of the
        /// year, on a return that says it paid for care.
        // Form 2441, line 2, column (d); Publication 503, Work-Related Expense Test.
        #[ask("How much did you pay during the year for someone to look after this child so that you could work?", "Count only care while you worked or looked for work (both of you, if you file jointly). Daycare, preschool, a babysitter, care before or after school and day camp count. Leave out kindergarten and later grades, overnight camp, summer school and tutoring; care on or after their 13th birthday; care given or paid for in another year; meals, clothes and outings that were charged separately; anything you list as a medical cost; what a government agency, an employer or a dependent care FSA paid or will pay back; and anything paid to your spouse, the child’s parent, your dependent, or a child of yours who was under 19 at the end of the year. Enter 0 if there was none.")]
        care_costs: Money,
        /// A relative's own income. Only matters for someone who isn't a young, student or disabled
        /// child, as do the next four.
        // Publication 501, Gross Income Test.
        #[ask("How much income did this person have?", "Count what is taxable, before any deductions, such as wages, interest, pensions, unemployment pay and rent. Leave out gifts, help from the government that isn’t taxed, and Social Security, unless they had enough other income for some of it to be taxed. Enter 0 if they had none.")]
        gross_income: Money,
        /// Whether the filer provided over half of a relative's support.
        // Publication 501, Support Test (To Be a Qualifying Relative).
        #[ask("Did you pay for more than half of this person’s support?", "Compare what you paid with everything spent on their housing, food, clothes, medical care and other needs, including what they spent from their own money, such as Social Security. If they lived in a home that you own, count what it would cost to rent as paid by you. Money that they saved doesn’t count.")]
        over_half_of_support: bool,
        /// Whether anything unusual could change who may claim a relative.
        #[ask("Does any of these apply to this person?", "They were married at the end of the year, died during the year, don’t have a Social Security number or ITIN that was issued before this return is due (including any extension), or weren’t a US citizen, US national or US resident. Or they lived with you outside the US. Or someone else could claim them, such as a parent they lived with while under 19, a student under 24, or disabled. Or you and others share their support and agreed who claims them.")]
        special_relative: bool,
        /// Whether they lived with the filer for more than half of the year. For a child, it only matters
        /// if they weren't there all year.
        #[ask("Did this person live with you in the US for more than half of the year?", "Count time away at school, on vacation, in the hospital, in a nursing home for medical care or in military service as time at home. Time when you were away for reasons like these counts too. For a child who also lived somewhere else, such as with their other parent, it takes at least 183 nights with you (184 in 2024), and having more nights than the other parent isn’t enough. Exactly half is no. If they were born this year, or placed with you this year by an agency or a court or to be adopted, count only the time since then, and say yes if they were with you for more than half of it. If they died this year, count only the time they were alive, and say yes if they were with you for more than half of it.")]
        lived_with_you_most_of_year: bool,
        /// How many months a child lived with the filer. Only matters for the earned income credit, for a
        /// child who wasn't there all year and wasn't born during it. One who died during it has 12. Under 6
        /// can't be more than half.
        // Schedule EIC (Form 1040), line 6.
        #[ask("How many months did this child live with you in the US?", "If it was more than half of the year but less than 7 months, enter 7. If they died this year, enter 12.")]
        months_lived_with_you: u32,
        /// Whether the other parent let the filer claim their child. Only matters for a parent's own child
        /// who was there for half of the year or less.
        // Publication 501, Children of divorced or separated parents (or parents who live apart), and
        // Written declaration.
        #[ask("Did this child’s other parent sign Form 8332 so that you can claim this child this year?", "A similar statement with the same information and no conditions also counts. You have to mail a copy with your return. Say no if you only have a divorce decree or an agreement. Say no if the child spent more nights with you than with their other parent, or the same number and your adjusted gross income was higher, because then the form doesn’t work for you. Say no too unless you and the other parent are divorced, legally separated, separated under a written agreement or lived apart for all of the last 6 months of the year; the child lived with the two of you for more than half of the year; and the two of you paid more than half of what the child’s support cost, counting what a parent’s new spouse paid. If you file jointly, this can be about your spouse and the child’s other parent.")]
        other_parent_released: bool,
        /// Whether anything unusual could stop a parent from claiming a child whom the other parent
        /// released.
        #[ask("Does any of these apply to this child?", "More than half of their living costs were paid with their own money, which includes Social Security that they got, such as survivor benefits. They were married at the end of the year, died during the year, became independent of their parents under state law, don’t have a Social Security number that was issued before this return is due (including any extension), or weren’t a US citizen, US national or US resident. Or the other parent took back what they signed for this year.")]
        special_released: bool,
        /// Whether the filer kept up the home of a parent who lived somewhere else.
        // Instructions for Form 1040, Head of Household, Test 1; Publication 501, Special rule for parent.
        #[ask("Did you pay more than half of what it cost to keep up this parent’s home for the whole year?", "It must have been their main home all year. Paying more than half of the cost of a rest home or a home for the elderly counts too. Money in their own name, such as their Social Security, counts as paid by them.")]
        kept_up_their_home: bool,
        /// Whether they have a Social Security number that the child tax credit and the earned
        /// income credit need. Only matters under 17, or when income is low.
        #[ask("Is this child’s Social Security number valid for work?", "If the child has died, answer for the card they had. It is if it was issued before this return is due (including any extension), on a card that doesn’t say “Not valid for employment” or need a work authorization that has ended.")]
        ssn_valid_for_work: bool,
        /// Whether they were a full-time student. Only matters from 19 to 23.
        #[ask("Was this person a full-time student during any part of five months of the year?", "A school counts if it has a regular teaching staff, courses and students. So does a full-time farm training course from a school or a government agency. Online-only schools, correspondence schools and on-the-job training don’t count.")]
        full_time_student: bool,
        /// Whether they were permanently and totally disabled. Only matters from 19, unless they
        /// were a student under 24.
        #[ask("Was this person permanently and totally disabled at any time in the year?", "It means they couldn’t do any substantial paid work because of a physical or mental condition that a doctor says has lasted or will last at least a year, or can lead to death.")]
        disabled: bool,
        /// Whether they couldn't look after themselves. Only Massachusetts needs it, from 13.
        // mass.gov, Massachusetts Child and Family Tax Credit, Qualifying Individuals; Publication 503,
        // Persons not able to care for themselves.
        #[ask("Was this person physically or mentally unable to care for themselves at the end of the year?", "If they died this year, answer for when they were alive. It means they couldn’t dress, wash or feed themselves, or needed constant attention so that they didn’t hurt themselves or others. Massachusetts gives a credit for someone of 13 or older like this.")]
        cannot_care_for_self: bool,
        /// Whether they were a citizen or national. Only New York needs it, from 2025, under 17.
        // Instructions for Form IT-213 (2025), Qualifying child.
        #[ask("Is or was this child a US citizen or US national?", "People born in American Samoa are US nationals. New York’s child credit needs this. A child with a green card or a visa is neither.")]
        citizen_or_national: bool,
    }
}
