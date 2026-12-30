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
  "facts.person.can_be_claimed": "Could someone else, such as a parent, claim your spouse as a dependent, even if they chose not to?",
  "facts.person.ssn_valid_for_work":
    "Was your spouse’s Social Security number issued before this return is due (including any extension), on a card that doesn’t say “Not valid for employment” or need a work authorization that has ended?",
  "facts.person.has_taxed_ira_money":
    "Has your spouse ever put money into a traditional IRA without deducting it, moved after-tax money into one from a plan at work, which Form 8606 keeps track of, or taken back a contribution to an IRA this year?",
  "facts.person.nonresident_alien":
    "Was your spouse a nonresident alien for US tax at any time in the year, as many students, teachers and trainees on F, J, M or Q visas are, even if they chose to be taxed as a resident?",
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
  "facts.identity.gives_to_campaign_fund":
    "Does your spouse want $3 of federal tax money to go to the Presidential Election Campaign Fund, which doesn’t change the tax or refund?",
  "facts.new_york_person.city_residence":
    "Was New York City (the Bronx, Brooklyn, Manhattan, Queens and Staten Island) your spouse’s permanent home, even if they were away from it for some of the year?",
  "facts.new_york_person.has_city_living_quarters":
    "At any time in the year, did your spouse have, or have the use of, an apartment, a house or other living quarters in New York City, including a place that family or an employer kept mainly for them, even if they never stayed there?",
  "facts.new_york_person.days_in_city":
    "On how many days was your spouse in New York City for any reason, counting any part of a day, but not days when they only went through it to catch a plane, train or bus?",
  "facts.new_york_person.had_yonkers_ties":
    "Did your spouse live or work in Yonkers, or have the use of living quarters there, at any time in the year?",
  "facts.massachusetts_person.health_insurance":
    "What health insurance did your spouse have for the whole year that met Massachusetts’s standard (their Form MA 1099-HC says so with “Full-year minimum creditable coverage”)?",
  "facts.massachusetts_person.insurer":
    "What is the name of your spouse’s health insurance company, or of the program (box 1 of Form MA 1099-HC), in 36 characters or fewer?",
  "facts.massachusetts_person.insurer_id":
    "What is the federal identification number of your spouse’s insurance company (box 2 of Form MA 1099-HC)?",
  "facts.massachusetts_person.subscriber_number":
    "What is your spouse’s subscriber number (on Form MA 1099-HC, or the identification number on their insurance card)?",
  "facts.massachusetts_person.second_insurer":
    "What is the name of your spouse’s other insurance company (box 1 of its Form MA 1099-HC), in 17 characters or fewer?",
  "facts.massachusetts_person.second_insurer_id":
    "What is the federal identification number of your spouse’s other insurance company (box 2 of its Form MA 1099-HC)?",
  "facts.massachusetts_person.second_subscriber_number": "What is your spouse’s subscriber number with the other insurance company?",
  "facts.massachusetts_person.gives_to_campaign_fund":
    "Does your spouse want $1 to go to the State Election Campaign Fund, which doesn’t change the tax or refund?",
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
  "facts.new_york_person.city_residence": {
    PartOfYear: "For only part of the year, or they were away from the city nearly all year and kept no home there",
  },
  "facts.massachusetts_person.health_insurance": {
    NotAllYear: "They didn’t have insurance that meets the standard for the whole year",
  },
};
