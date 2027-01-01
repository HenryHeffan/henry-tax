// The questions about each person, in words for someone answering about their spouse. The compiler checks
// that none is missing, and a test checks that none of them says "you".
import type { AnswerFact } from "./engine/generated/types";

type AboutPerson = Extract<
  AnswerFact,
  `facts.person.${string}` | `facts.identity.${string}` | `facts.new_york_person.${string}` | `facts.massachusetts_person.${string}`
>;

export const SPOUSE_QUESTIONS: Readonly<Record<AboutPerson, string>> = {
  "facts.person.home_state": "Which state was your spouse’s permanent home all year?",
  "facts.person.birth_date": "When was your spouse born?",
  "facts.person.blind": "Was your spouse legally blind at the end of the year?",
  "facts.person.can_be_claimed": "Could someone else, such as a parent, claim your spouse as a dependent, even if they chose not to? Say yes even if nobody does. Someone who files jointly usually can’t be claimed, unless the joint return is only to get back tax that was already paid.",
  "facts.person.ssn_valid_for_work": "Is your spouse’s Social Security number valid for work? It is if it was issued before this return is due (including any extension), on a card that doesn’t say “Not valid for employment” or need a work authorization that has ended.",
  "facts.person.ira_contributions": "How much did your spouse put into traditional IRAs for this year? Include money that went in after the year ended, by the April due date, if they told the IRA that it was for this year. Leave out money for the year before, money they took back in time, Roth IRAs, and money moved from another plan. Enter 0 if they put in nothing.",
  "facts.person.roth_ira_contributions": "How much did your spouse put into Roth IRAs for this year? One yearly limit covers both kinds. Leave out money that they converted, moved from another account, or took back in time. Enter 0 if they put in nothing.",
  "facts.person.was_full_time_student": "Was your spouse a full-time student during any part of five months of the year? The months don’t have to be in a row. Technical and trade schools count, and so does a full-time farm training course from a school or a government. Training on the job and schools that only teach by mail or online don’t.",
  "facts.person.own_457b_savings": "How much of the amount with code G on your spouse’s W-2 did they save from their own pay, in a plan of a state or local government? Code G is a 457(b) plan, and can include what their employer put in. Their last pay stub of the year or their plan’s statement shows what came from them. Enter 0 if their employer isn’t a government, such as a hospital or a charity.",
  "facts.person.hsa_contributions": "How much did your spouse put into their own HSA for this year, without counting code W on their W-2? Include what anyone but their employer put in for them, money taken from their pay after tax, and money that went in after the year ended, by the April due date, if it was for this year. Leave out money for the year before, money that they took back in time, money moved from another account, and anything that box 12 of their W-2 shows with code W. Enter 0 if there was none.",
  "facts.person.hsa_coverage": "Which high-deductible health plan did your spouse have? If they or their spouse had one for a family, choose that one. To count for all 12 months, they must have had the plan on the first day of each month, with no Medicare and nothing else that paid for ordinary medical care. An FSA or HRA counts as that, even through the other spouse’s job, unless it was only for dental, vision or preventive care, or only paid after the plan’s deductible. Insurance for accidents, disability, dental, vision or long-term care, and telehealth, are fine.",
  "facts.person.hsa_withdrawals": "How much did your spouse take out of their HSA this year? Copy box 1 of Form 1099-SA, and add them up if they got several. Enter 0 if they took nothing out.",
  "facts.person.hsa_only_for_medical": "Did your spouse spend all of that on medical expenses that count? They count if they were for the couple or their dependents, came after your spouse opened the HSA, and weren’t paid by insurance or anyone else. Doctors, dentists, glasses and medicine count, even without a prescription. Insurance premiums only count for COBRA, long-term care, cover while on unemployment pay, or Medicare from age 65 (but not Medigap).",
  "facts.person.has_unusual_hsa": "Does any of these apply to your spouse’s HSA? Money moved into it from an IRA, or they moved money from one HSA to another themselves. They took back money that was put in, or put in too much in an earlier year and left it there. They also had an Archer MSA. They inherited the HSA, or used it as security for a loan. Their employer put money in for a different year than their W-2. They once put in the full amount for a year without having the plan all year, and stopped having it this year.",
  "facts.person.has_taxed_ira_money": "Has your spouse ever put after-tax money into a traditional IRA? It counts if they put money into one without deducting it, moved after-tax money into one from a plan at work, or took back a contribution to an IRA this year. Form 8606 keeps track of after-tax money.",
  "facts.person.nonresident_alien": "Was your spouse a nonresident alien for US tax at any time in the year? Many students, teachers and trainees on F, J, M or Q visas are. It counts even if they chose to be taxed as a resident.",
  "facts.person.had_church_pay":
    "Was your spouse paid as a member of the clergy, or by a church or religious organization that didn’t withhold Social Security and Medicare tax?",
  "facts.person.had_foreign_government_pay":
    "During the year, did your spouse work in the United States, as a US citizen, for a foreign government or something it owns, the United Nations or another international organization?",
  "facts.identity.first_name": "What is your spouse’s first name, as on their Social Security card?",
  "facts.identity.middle_initial": "What is your spouse’s middle initial, if they have one?",
  "facts.identity.last_name": "What is your spouse’s last name, as on their Social Security card?",
  "facts.identity.social_security_number": "What is your spouse’s Social Security number?",
  "facts.identity.occupation": "What is your spouse’s occupation?",
  "facts.identity.protection_pin":
    "If the IRS gave your spouse an Identity Protection PIN (IP PIN), what are the 6 digits of the newest one?",
  "facts.identity.gives_to_campaign_fund": "Does your spouse want $3 of federal tax money to go to the Presidential Election Campaign Fund? It doesn’t change the tax or refund.",
  "facts.new_york_person.city_residence": "Was New York City your spouse’s permanent home? It is the Bronx, Brooklyn, Manhattan, Queens and Staten Island. It counts even if they were away from it for some of the year.",
  "facts.new_york_person.has_city_living_quarters": "Did your spouse have living quarters in New York City at any time in the year? Count an apartment, a house or anything else that they had or could use, including a place that family or an employer kept mainly for them, even if they never stayed there.",
  "facts.new_york_person.days_in_city": "On how many days was your spouse in New York City for any reason? Count any part of a day, but not days when they only went through it to catch a plane, train or bus.",
  "facts.new_york_person.had_yonkers_ties":
    "Did your spouse live or work in Yonkers, or have the use of living quarters there, at any time in the year?",
  "facts.new_york_person.self_employed_near_city":
    "Did your spouse do any of their work for themselves in New York City, or in Dutchess, Nassau, Orange, Putnam, Rockland, Suffolk or Westchester County?",
  "facts.massachusetts_person.health_insurance": "What health insurance did your spouse have for the whole year that met Massachusetts’s standard? Their Form MA 1099-HC says so with “Full-year minimum creditable coverage”.",
  "facts.massachusetts_person.insurer": "What is the name of your spouse’s health insurance company, or of the program? Copy box 1 of Form MA 1099-HC, in 36 characters or fewer.",
  "facts.massachusetts_person.insurer_id": "What is the federal identification number of your spouse’s insurance company? Copy box 2 of Form MA 1099-HC.",
  "facts.massachusetts_person.subscriber_number": "What is your spouse’s subscriber number? It is on Form MA 1099-HC, or use the identification number on their insurance card.",
  "facts.massachusetts_person.second_insurer": "What is the name of your spouse’s other insurance company? Copy box 1 of its Form MA 1099-HC, in 17 characters or fewer.",
  "facts.massachusetts_person.second_insurer_id": "What is the federal identification number of your spouse’s other insurance company? Copy box 2 of its Form MA 1099-HC.",
  "facts.massachusetts_person.second_subscriber_number": "What is your spouse’s subscriber number with the other insurance company?",
  "facts.massachusetts_person.gives_to_campaign_fund": "Does your spouse want $1 to go to the State Election Campaign Fund? It doesn’t change the tax or refund.",
  "facts.massachusetts_person.recent_veteran":
    "Is your spouse a veteran of active service in Operation Enduring Freedom, Iraqi Freedom, Noble Eagle or Sinai Peninsula, who was discharged under honorable conditions and lived in Massachusetts for the six months before they joined?",
  "facts.massachusetts_person.changed_name": "Did your spouse legally change their name since their last Massachusetts tax return?",
};

/** Choices whose words would otherwise be about the person who is typing. */
export const SPOUSE_CODES: { readonly [fact: string]: { readonly [code: string]: string } } = {
  "facts.person.home_state": {
    MoreThanOne:
      "They moved, or they had a home in another state too and were there for about half of the year or more, or they were away nearly all year and kept no home in their own state",
    NoState: "Their permanent home wasn’t in any state. Working or studying abroad for a time doesn’t change it.",
  },
  "facts.person.hsa_coverage": {
    JustMe: "A plan for only them, and neither spouse had a family plan, for all 12 months",
    Family: "A family plan, theirs or their spouse’s, for all 12 months",
  },
  "facts.new_york_person.city_residence": {
    PartOfYear: "For only part of the year, or they were away from the city nearly all year and kept no home there",
  },
  "facts.massachusetts_person.health_insurance": {
    NotAllYear: "They didn’t have insurance that meets the standard for the whole year",
  },
};
