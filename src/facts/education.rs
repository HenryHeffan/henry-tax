//! Students whose costs of college or other study may give a credit, as Form 8863 asks.

use crate::engine::{EntityId, Money, list};

list! {
    /// A student whose costs were paid, copied from their Form 1098-T and from receipts.
    #[ask("Have you listed every student whose college or other study costs were paid?")]
    facts.students, belongs_to = owner {
        /// The student, or either spouse for a dependent.
        #[ask("Who is the student (either of you, if it is a dependent)?")]
        owner: EntityId,
        /// The student's name.
        #[ask("What is the student’s full name?")]
        name: String,
        /// The student's Social Security number or ITIN.
        #[ask("What is the student’s Social Security number or ITIN?")]
        number: String,
        /// The school's name.
        #[ask("What is the name of the school?", "It is on Form 1098-T.")]
        school: String,
        /// The school's street address.
        #[ask("What is the school’s street address?")]
        street: String,
        /// The rest of the school's address.
        #[ask("What is the school’s city, state and ZIP code?", "Enter it like Albany, NY 12207.")]
        city: String,
        /// The school's employer identification number.
        // Instructions for Form 8863, line 22.
        #[ask("What is the school’s employer identification number (EIN)?", "It is on Form 1098-T, as the filer’s number.")]
        school_number: String,
        /// Whether last year's Form 1098-T had box 7 checked.
        // Form 8863, line 22(3).
        #[ask("Did this school send the student a Form 1098-T for the year before, with box 7 checked?", "Box 7 says that the amount includes money for a term that started from January to March of the next year.")]
        paid_ahead_last_year: bool,
        /// Tuition and required fees that were paid.
        // Instructions for Form 8863, Qualified Education Expenses and Prepaid Expenses.
        #[ask("How much was paid during the year for tuition and required fees?", "Count what you, the student or anyone else paid, with loans or scholarships too, for terms that began this year or from January to March of the next. It can differ from box 1 of Form 1098-T. Count books and supplies here only if they had to be bought from the school. Leave out housing, food, insurance, health fees and travel, and sports, hobby or noncredit courses unless they are part of the degree. A course that builds job skills also counts, if the student wasn’t at least half-time in a program for a degree or certificate, or had finished four years of college.")]
        tuition: Money,
        /// Books and supplies that didn't have to be bought from the school.
        #[ask("How much was paid for other books, supplies and equipment that the courses needed?", "Leave out anything you counted as tuition and fees. This only counts for a student in the first four years of college who is at least half-time, so enter 0 for anyone else.")]
        books: Money,
        /// Help that wasn't taxed, and refunds.
        // Instructions for Form 8863, Adjusted Qualified Education Expenses Worksheet, line 2; Publication
        // 970, chapter 1, Veterans' Benefits. A grant counts in full even if some of it bought books that
        // don't (section 25A(g)(2)(A)).
        #[ask("How much tax-free help did the student get for these studies, and how much was refunded?", "Add up the scholarships, Pell and other grants, and help from an employer that weren’t taxed, all of them even if part went to books, and refunds from the school. Count what came after the year ended too. Box 5 of Form 1098-T has most scholarships and grants. From veterans’ benefits, count only what had to be spent on tuition, fees or books, not money for housing. Leave out loans, gifts, the family’s own money, and help for a term whose costs weren’t paid this year.")]
        help: Money,
        /// Whether the American opportunity credit was claimed for them in four earlier years.
        // Form 8863, line 23.
        #[ask("Has the American opportunity credit been claimed for this student in four earlier years?", "Count every year in which anyone claimed it, such as a parent. It is on Form 8863 of those returns.")]
        claimed_four_times: bool,
        /// Whether they studied at least half-time for a degree.
        // Form 8863, line 24.
        #[ask("Was the student enrolled at least half-time, in a program that leads to a degree or certificate?", "It is enough if they were for one term that began this year, or for one that began from January to March of the next year and was paid for this year. Box 8 of Form 1098-T is checked if they were at least half-time.")]
        half_time_for_degree: bool,
        /// Whether they had finished four years of college before the year.
        // Form 8863, line 25.
        #[ask("Had the student finished the first four years of college before the year began?", "Say yes if a school had given them four years of credit for their courses. Credit from exams alone doesn’t count.")]
        finished_four_years: bool,
        /// Whether they were convicted of a drug felony.
        // Form 8863, line 26.
        #[ask("Was the student convicted of a felony for having or selling illegal drugs before the year ended?", "Form 8863 asks this about anyone who could have the American opportunity credit.")]
        drug_felony: bool,
        /// Whether their costs need more than the main part of the form.
        // Instructions for Form 8863, Form 1098-T requirement, Student qualifications, Eligible Educational
        // Institution, Credit recapture, and line 22.
        #[ask("Does any of these apply to this student?", "They aren’t you, your spouse or someone on your list of dependents, or the other parent claims them because you signed Form 8332. They studied at more than one school this year, or at one outside the US. The school can’t take part in US student aid programs, or didn’t send a Form 1098-T for this year. They had no Social Security number or ITIN when this return was due. Some of the same costs were paid with tax-free money from a 529 or Coverdell account, or are deducted somewhere else. Part of a scholarship counts as their income.")]
        unusual: bool,
    }
}
