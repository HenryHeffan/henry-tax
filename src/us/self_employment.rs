//! Income from working for yourself: Schedule C and Schedule SE.

use super::numbers::{
    Form8995Limit, HomeOfficeMostArea, HomeOfficeRate, MealsRate, MileageRate,
    SelfEmploymentDeductionRate, SelfEmploymentIncomeRate, SelfEmploymentLeast,
    SelfEmploymentMedicareRate, SelfEmploymentSocialSecurityRate, SocialSecurityWageLimit,
};
use super::unhandled::{BusinessLoss, UnclearSelfEmployment, UnusualBusiness};
use super::{
    AdditionalIncome, BusinessIncome, EarnedBusinessIncome, EarnedIncome, HalfSelfEmploymentTax,
    IncomeBeforeBusinessDeduction, QualifiedBusinessIncome, SelfEmploymentTax, Unemployment, Wages,
    business, business_cost, found, needs, person,
};
use crate::engine::{
    Eval, In, List, Money, Param, Person, Rate, Return, RoundTo, Rounding, Rule, any_known, join,
    outcomes, read_all, rule,
};
use crate::facts::businesses::{self, costs};
use crate::facts::{self, BusinessCostKind, Businesses, FilingStatus, W2s, w2s};

const DOLLAR: RoundTo = RoundTo::Dollar;

#[rule(
    fact = business::GrossIncome,
    scope = Businesses,
    years = 2023..,
    cite = "Schedule C (Form 1040), lines 1 to 7",
)]
fn gross_income(receipts: In<businesses::Receipts>) -> Eval<Money> {
    Ok(receipts.get()?.round(DOLLAR, Rounding::HalfUp))
}

// Nobody without a car is asked about miles.
#[rule(
    fact = business::CarCosts,
    scope = Businesses,
    years = 2023..,
    cite = "Instructions for Schedule C (Form 1040), line 9",
)]
fn car_costs(
    rate: Param<MileageRate>,
    has: In<businesses::HasCarCosts>,
    miles: In<businesses::BusinessMiles>,
    parking: In<businesses::ParkingAndTolls>,
) -> Eval<Money> {
    if !has.get()? {
        return Ok(Money::ZERO);
    }
    let (rate, miles, parking) = read_all!(rate, miles, parking)?;
    let driven = Money::dollars(i64::from(miles)) * rate;
    Ok((driven + parking.into()).round(DOLLAR, Rounding::HalfUp))
}

#[rule(
    fact = business::DeductibleMeals,
    scope = Businesses,
    years = 2023..,
    cite = "Instructions for Schedule C (Form 1040), line 24b",
)]
fn deductible_meals(
    rate: Param<MealsRate>,
    costs: List<businesses::Costs, (costs::Kind, costs::Amount)>,
) -> Eval<Money> {
    let meals = costs
        .only(costs::Kind, |kind| kind == BusinessCostKind::Meals)
        .sum(costs::Amount);
    Ok((meals? * rate.get()?).round(DOLLAR, Rounding::HalfUp))
}

fn cost_of(
    costs: List<businesses::Costs, (costs::Kind, costs::Amount)>,
    wanted: BusinessCostKind,
) -> Eval<Money> {
    let total = costs
        .only(costs::Kind, |kind| kind == wanted)
        .sum(costs::Amount)?;
    Ok(total.round(DOLLAR, Rounding::HalfUp))
}

#[rule(
    fact = business::Advertising,
    scope = Businesses,
    years = 2023..,
    cite = "Schedule C (Form 1040), line 8",
)]
fn advertising(costs: List<businesses::Costs, (costs::Kind, costs::Amount)>) -> Eval<Money> {
    cost_of(costs, BusinessCostKind::Advertising)
}

#[rule(
    fact = business::Commissions,
    scope = Businesses,
    years = 2023..,
    cite = "Schedule C (Form 1040), line 10",
)]
fn commissions(costs: List<businesses::Costs, (costs::Kind, costs::Amount)>) -> Eval<Money> {
    cost_of(costs, BusinessCostKind::Commissions)
}

#[rule(
    fact = business::ContractLabor,
    scope = Businesses,
    years = 2023..,
    cite = "Schedule C (Form 1040), line 11",
)]
fn contract_labor(costs: List<businesses::Costs, (costs::Kind, costs::Amount)>) -> Eval<Money> {
    cost_of(costs, BusinessCostKind::ContractLabor)
}

#[rule(
    fact = business::Insurance,
    scope = Businesses,
    years = 2023..,
    cite = "Schedule C (Form 1040), line 15",
)]
fn insurance(costs: List<businesses::Costs, (costs::Kind, costs::Amount)>) -> Eval<Money> {
    cost_of(costs, BusinessCostKind::Insurance)
}

#[rule(
    fact = business::Professional,
    scope = Businesses,
    years = 2023..,
    cite = "Schedule C (Form 1040), line 17",
)]
fn professional(costs: List<businesses::Costs, (costs::Kind, costs::Amount)>) -> Eval<Money> {
    cost_of(costs, BusinessCostKind::Professional)
}

#[rule(
    fact = business::Office,
    scope = Businesses,
    years = 2023..,
    cite = "Schedule C (Form 1040), line 18",
)]
fn office(costs: List<businesses::Costs, (costs::Kind, costs::Amount)>) -> Eval<Money> {
    cost_of(costs, BusinessCostKind::Office)
}

#[rule(
    fact = business::Supplies,
    scope = Businesses,
    years = 2023..,
    cite = "Schedule C (Form 1040), line 22",
)]
fn supplies(costs: List<businesses::Costs, (costs::Kind, costs::Amount)>) -> Eval<Money> {
    cost_of(costs, BusinessCostKind::Supplies)
}

#[rule(
    fact = business::Taxes,
    scope = Businesses,
    years = 2023..,
    cite = "Schedule C (Form 1040), line 23",
)]
fn taxes(costs: List<businesses::Costs, (costs::Kind, costs::Amount)>) -> Eval<Money> {
    cost_of(costs, BusinessCostKind::Taxes)
}

#[rule(
    fact = business::Travel,
    scope = Businesses,
    years = 2023..,
    cite = "Schedule C (Form 1040), line 24a",
)]
fn travel(costs: List<businesses::Costs, (costs::Kind, costs::Amount)>) -> Eval<Money> {
    cost_of(costs, BusinessCostKind::Travel)
}

#[rule(
    fact = business::Utilities,
    scope = Businesses,
    years = 2023..,
    cite = "Schedule C (Form 1040), line 25",
)]
fn utilities(costs: List<businesses::Costs, (costs::Kind, costs::Amount)>) -> Eval<Money> {
    cost_of(costs, BusinessCostKind::Utilities)
}

#[rule(
    fact = business::EquipmentRent,
    scope = Businesses,
    years = 2023..,
    cite = "Schedule C (Form 1040), line 20a",
)]
fn equipment_rent(costs: List<businesses::Costs, (costs::Kind, costs::Amount)>) -> Eval<Money> {
    cost_of(costs, BusinessCostKind::EquipmentRent)
}

#[rule(
    fact = business::Rent,
    scope = Businesses,
    years = 2023..,
    cite = "Schedule C (Form 1040), line 20b",
)]
fn rent(costs: List<businesses::Costs, (costs::Kind, costs::Amount)>) -> Eval<Money> {
    cost_of(costs, BusinessCostKind::Rent)
}

#[rule(
    fact = business::Repairs,
    scope = Businesses,
    years = 2023..,
    cite = "Schedule C (Form 1040), line 21",
)]
fn repairs(costs: List<businesses::Costs, (costs::Kind, costs::Amount)>) -> Eval<Money> {
    cost_of(costs, BusinessCostKind::Repairs)
}

#[rule(
    fact = business::Interest,
    scope = Businesses,
    years = 2023..,
    cite = "Schedule C (Form 1040), line 16b",
)]
fn interest(costs: List<businesses::Costs, (costs::Kind, costs::Amount)>) -> Eval<Money> {
    cost_of(costs, BusinessCostKind::Interest)
}

#[rule(
    fact = business::OtherCosts,
    scope = Businesses,
    years = 2023..,
    cite = "Schedule C (Form 1040), line 48",
)]
fn other_costs(costs: List<businesses::Costs, (costs::Kind, costs::Amount)>) -> Eval<Money> {
    cost_of(costs, BusinessCostKind::SomethingElse)
}

// Equipment, a home office and employees stop the return, so no other line has anything.
#[rule(
    fact = business::TotalCosts,
    scope = Businesses,
    years = 2023..,
    cite = "Schedule C (Form 1040), line 28",
)]
#[expect(clippy::too_many_arguments, reason = "one for each line that is added")]
fn total_costs(
    advertising: In<business::Advertising>,
    commissions: In<business::Commissions>,
    contract_labor: In<business::ContractLabor>,
    insurance: In<business::Insurance>,
    professional: In<business::Professional>,
    office: In<business::Office>,
    supplies: In<business::Supplies>,
    taxes: In<business::Taxes>,
    travel: In<business::Travel>,
    utilities: In<business::Utilities>,
    equipment_rent: In<business::EquipmentRent>,
    rent: In<business::Rent>,
    repairs: In<business::Repairs>,
    interest: In<business::Interest>,
    other_costs: In<business::OtherCosts>,
    car: In<business::CarCosts>,
    meals: In<business::DeductibleMeals>,
) -> Eval<Money> {
    let (first, (second, (rent_of_equipment, third))) = join(
        read_all!(
            advertising,
            commissions,
            contract_labor,
            insurance,
            professional,
            office
        ),
        join(
            read_all!(supplies, taxes, travel, utilities, other_costs),
            join(
                equipment_rent.get(),
                read_all!(rent, repairs, interest, car, meals),
            ),
        ),
    )?;
    let (advertising, commissions, contract_labor, insurance, professional, office) = first;
    let (supplies, taxes, travel, utilities, other_costs) = second;
    let (rent, repairs, interest, car, meals) = third;
    Ok(advertising
        + commissions
        + contract_labor
        + insurance
        + professional
        + office
        + supplies
        + taxes
        + travel
        + utilities
        + rent_of_equipment
        + rent
        + repairs
        + interest
        + other_costs
        + car
        + meals)
}

#[rule(
    fact = business::TentativeProfit,
    scope = Businesses,
    years = 2023..,
    cite = "Schedule C (Form 1040), line 29",
)]
fn tentative_profit(
    income: In<business::GrossIncome>,
    costs: In<business::TotalCosts>,
) -> Eval<Money> {
    let (income, costs) = read_all!(income, costs)?;
    Ok(income - costs)
}

// It can't make a loss, and what is over the limit isn't kept for another year. Nobody without an
// office is asked about its size.
#[rule(
    fact = business::HomeOffice,
    scope = Businesses,
    years = 2023..,
    cite = "Instructions for Schedule C (Form 1040), line 30, Simplified Method Worksheet",
)]
fn home_office(
    rate: Param<HomeOfficeRate>,
    most: Param<HomeOfficeMostArea>,
    has: In<businesses::UsesHomeOffice>,
    area: In<businesses::OfficeSquareFeet>,
    profit: In<business::TentativeProfit>,
) -> Eval<Money> {
    if !has.get()? {
        return Ok(Money::ZERO);
    }
    let (rate, most, area, profit) = read_all!(rate, most, area, profit)?;
    Ok(rate.times(area.min(most)).min(profit).max(Money::ZERO))
}

#[rule(
    fact = business::Profit,
    scope = Businesses,
    years = 2023..,
    cite = "Schedule C (Form 1040), line 31",
)]
fn profit(
    tentative: In<business::TentativeProfit>,
    office: In<business::HomeOffice>,
) -> Eval<Money> {
    let (tentative, office) = read_all!(tentative, office)?;
    Ok(tentative - office)
}

// Each of these needs a form or a worksheet that we don't have. An IRA is here because its limit
// depends on what someone earned from the business.
#[rule(
    fact = found::UnusualBusiness,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Schedule C (Form 1040); Instructions for Schedule SE (Form 1040), \
            More Than One Business; Instructions for Form 8995, line 3; Publication 590-A, \
            What Is Compensation",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "one for each thing that stops it"
)]
fn unusual_business(
    any: In<facts::HasSelfEmployment>,
    all: List<Businesses, businesses::Owner>,
    unusual: List<Businesses, businesses::IsUnusual>,
    cars: List<Businesses, (businesses::HasCarCosts, businesses::HasUnusualCar)>,
    offices: List<Businesses, (businesses::UsesHomeOffice, businesses::HasUnusualHomeOffice)>,
    receipts: List<Businesses, businesses::Receipts>,
    several_offices: List<Person, person::HasSeveralHomeOffices>,
    deductions: In<facts::HasSelfEmployedDeductions>,
    losses: In<facts::HasBusinessLossCarryover>,
    ira: In<facts::PutMoneyInIra>,
) -> Eval<bool> {
    if !any.get()? {
        return Ok(false);
    }
    any_known([
        unusual.any(businesses::IsUnusual, |yes| yes),
        (cars.only(businesses::HasCarCosts, |yes| yes)).any(businesses::HasUnusualCar, |yes| yes),
        (offices.only(businesses::UsesHomeOffice, |yes| yes))
            .any(businesses::HasUnusualHomeOffice, |yes| yes),
        // Form 8995 has room for five.
        all.count().map(|count| count > 5),
        receipts.any(businesses::Receipts, |paid| paid < Money::ZERO),
        several_offices.any(person::HasSeveralHomeOffices, |yes| yes),
        deductions.get(),
        losses.get(),
        ira.get(),
    ])
}

#[rule(
    fact = found::BusinessTips,
    scope = Return,
    years = 2025..,
    cite = "Schedule 1-A (Form 1040) (2025), line 5, and its instructions",
)]
fn business_tips(
    any: In<facts::HasSelfEmployment>,
    tips: In<facts::HasBusinessTips>,
) -> Eval<bool> {
    Ok(any.get()? && tips.get()?)
}

#[rule(
    fact = person::HasSeveralBusinesses,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Schedule SE (Form 1040), More Than One Business",
)]
fn has_several_businesses(own: List<Businesses, businesses::Receipts>) -> Eval<bool> {
    Ok(own.count()? > 1)
}

// All their offices share one limit of 300 square feet, and they can split it as they like.
#[rule(
    fact = person::HasSeveralHomeOffices,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Schedule C (Form 1040), line 30, Electing to use the simplified method",
)]
fn has_several_home_offices(
    several: In<person::HasSeveralBusinesses>,
    own: List<Businesses, businesses::UsesHomeOffice>,
) -> Eval<bool> {
    if !several.get()? {
        return Ok(false);
    }
    Ok(own.only(businesses::UsesHomeOffice, |yes| yes).count()? > 1)
}

#[rule(
    fact = person::BusinessGrossIncome,
    scope = Person,
    years = 2023..,
    cite = "26 CFR 1.199A-3(b)(1)(vi); Schedule C (Form 1040), line 7",
)]
fn business_gross_income(own: List<Businesses, business::GrossIncome>) -> Eval<Money> {
    own.sum(business::GrossIncome)
}

#[rule(
    fact = found::BusinessLoss,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Schedule C (Form 1040), lines 31 and 32",
)]
fn business_loss(
    any: In<facts::HasSelfEmployment>,
    profits: List<Businesses, business::Profit>,
) -> Eval<bool> {
    if !any.get()? {
        return Ok(false);
    }
    profits.any(business::Profit, |profit| profit < Money::ZERO)
}

#[rule(
    fact = person::SelfEmploymentProfit,
    scope = Person,
    years = 2023..,
    cite = "Schedule SE (Form 1040), lines 2 and 3",
)]
fn self_employment_profit(
    any: In<facts::HasSelfEmployment>,
    profits: List<Businesses, business::Profit>,
    unusual: In<UnusualBusiness>,
    loss: In<BusinessLoss>,
) -> Eval<Money> {
    if !any.get()? {
        return Ok(Money::ZERO);
    }
    let (profit, _) = join(profits.sum(business::Profit), read_all!(unusual, loss))?;
    Ok(profit)
}

#[rule(
    fact = person::NetSelfEmployment,
    scope = Person,
    years = 2023..,
    cite = "Schedule SE (Form 1040), line 4a",
)]
fn net_self_employment(
    share: Param<SelfEmploymentIncomeRate>,
    profit: In<person::SelfEmploymentProfit>,
) -> Eval<Money> {
    let (share, profit) = read_all!(share, profit)?;
    Ok(share_of(profit, share))
}

// A profit of $433 leaves $399.88, which is under $400 but is $400 in whole dollars. The instructions
// don't say which counts.
#[rule(
    fact = found::UnclearSelfEmployment,
    scope = Return,
    years = 2023..,
    cite = "Schedule SE (Form 1040), line 4c; Instructions for Form 1040, Rounding Off to Whole Dollars",
)]
fn unclear_self_employment(
    share: Param<SelfEmploymentIncomeRate>,
    least: Param<SelfEmploymentLeast>,
    profits: List<Person, person::SelfEmploymentProfit>,
) -> Eval<bool> {
    let (share, least) = read_all!(share, least)?;
    profits.any(person::SelfEmploymentProfit, |profit| {
        let cents = (profit * share).round(RoundTo::Cent, Rounding::HalfUp);
        cents < least && share_of(profit, share) >= least
    })
}

#[rule(
    fact = person::TaxedSelfEmployment,
    scope = Person,
    years = 2023..,
    cite = "Schedule SE (Form 1040), lines 4c and 6",
)]
fn taxed_self_employment(
    least: Param<SelfEmploymentLeast>,
    net: In<person::NetSelfEmployment>,
    unclear: In<UnclearSelfEmployment>,
) -> Eval<Money> {
    let (least, net, _) = read_all!(least, net, unclear)?;
    Ok(if net < least { Money::ZERO } else { net })
}

#[rule(
    fact = person::SocialSecurityPay,
    scope = Person,
    years = 2023..,
    cite = "Schedule SE (Form 1040), lines 8a and 8d",
)]
fn social_security_pay(
    wages: List<W2s, w2s::SocialSecurityWages>,
    tips: List<W2s, w2s::SocialSecurityTips>,
) -> Eval<Money> {
    let paid = wages.sum(w2s::SocialSecurityWages)? + tips.sum(w2s::SocialSecurityTips)?;
    Ok(paid.round(DOLLAR, Rounding::HalfUp))
}

// Boxes 3 and 7 of their own W-2s use up the limit first.
#[rule(
    fact = person::SocialSecurityRoom,
    scope = Person,
    years = 2023..,
    cite = "Schedule SE (Form 1040), lines 7 to 9",
)]
fn social_security_room(
    limit: Param<SocialSecurityWageLimit>,
    paid: In<person::SocialSecurityPay>,
) -> Eval<Money> {
    let (limit, paid) = read_all!(limit, paid)?;
    Ok((limit - paid).max(Money::ZERO))
}

fn share_of(amount: Money, rate: Rate) -> Money {
    (amount * rate).round(DOLLAR, Rounding::HalfUp)
}

#[rule(
    fact = person::SelfEmploymentSocialSecurity,
    scope = Person,
    years = 2023..,
    cite = "Schedule SE (Form 1040), line 10",
)]
fn self_employment_social_security(
    rate: Param<SelfEmploymentSocialSecurityRate>,
    net: In<person::TaxedSelfEmployment>,
    room: In<person::SocialSecurityRoom>,
) -> Eval<Money> {
    let net = net.get()?;
    if net == Money::ZERO {
        return Ok(Money::ZERO);
    }
    let (rate, room) = read_all!(rate, room)?;
    Ok(share_of(net.min(room), rate))
}

#[rule(
    fact = person::SelfEmploymentMedicare,
    scope = Person,
    years = 2023..,
    cite = "Schedule SE (Form 1040), line 11",
)]
fn self_employment_medicare(
    rate: Param<SelfEmploymentMedicareRate>,
    net: In<person::TaxedSelfEmployment>,
) -> Eval<Money> {
    let (rate, net) = read_all!(rate, net)?;
    Ok(share_of(net, rate))
}

#[rule(
    fact = person::SelfEmploymentTax,
    scope = Person,
    years = 2023..,
    cite = "Schedule SE (Form 1040), line 12",
)]
fn self_employment_tax_of_one(
    social_security: In<person::SelfEmploymentSocialSecurity>,
    medicare: In<person::SelfEmploymentMedicare>,
) -> Eval<Money> {
    let (social_security, medicare) = read_all!(social_security, medicare)?;
    Ok(social_security + medicare)
}

#[rule(
    fact = person::HalfSelfEmploymentTax,
    scope = Person,
    years = 2023..,
    cite = "Schedule SE (Form 1040), line 13",
)]
fn half_self_employment_tax_of_one(
    rate: Param<SelfEmploymentDeductionRate>,
    tax: In<person::SelfEmploymentTax>,
) -> Eval<Money> {
    let (rate, tax) = read_all!(rate, tax)?;
    Ok(share_of(tax, rate))
}

#[rule(
    fact = BusinessIncome,
    scope = Return,
    years = 2023..,
    cite = "Schedule 1 (Form 1040), line 3",
)]
fn business_income(people: List<Person, person::SelfEmploymentProfit>) -> Eval<Money> {
    people.sum(person::SelfEmploymentProfit)
}

#[rule(
    fact = AdditionalIncome,
    scope = Return,
    years = 2023..,
    cite = "Schedule 1 (Form 1040), line 10",
)]
fn additional_income(business: In<BusinessIncome>, unemployment: In<Unemployment>) -> Eval<Money> {
    let (business, unemployment) = read_all!(business, unemployment)?;
    Ok(business + unemployment)
}

#[rule(
    fact = SelfEmploymentTax,
    scope = Return,
    years = 2023..,
    cite = "Schedule 2 (Form 1040), line 4",
)]
fn self_employment_tax(people: List<Person, person::SelfEmploymentTax>) -> Eval<Money> {
    people.sum(person::SelfEmploymentTax)
}

#[rule(
    fact = HalfSelfEmploymentTax,
    scope = Return,
    years = 2023..,
    cite = "Schedule 1 (Form 1040), line 15",
)]
fn half_self_employment_tax(people: List<Person, person::HalfSelfEmploymentTax>) -> Eval<Money> {
    people.sum(person::HalfSelfEmploymentTax)
}

#[rule(
    fact = EarnedIncome,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Worksheet B for the earned income credit, line 4b; \
            Instructions for Schedule 8812 (Form 1040), line 18a",
)]
fn earned_income(wages: In<Wages>, business: In<EarnedBusinessIncome>) -> Eval<Money> {
    let (wages, business) = read_all!(wages, business)?;
    Ok(wages + business)
}

#[rule(
    fact = QualifiedBusinessIncome,
    scope = Return,
    years = 2023..,
    cite = "Form 8995, line 2; Instructions for Form 8995, Determining Your Qualified Business Income",
)]
fn qualified_business_income(
    any: In<facts::HasSelfEmployment>,
    business: In<BusinessIncome>,
    each: List<Businesses, business::QualifiedIncome>,
) -> Eval<Money> {
    if !any.get()? {
        return Ok(Money::ZERO);
    }
    let (_, total) = join(business.get(), each.sum(business::QualifiedIncome))?;
    Ok(total)
}

#[rule(
    fact = EarnedBusinessIncome,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Worksheet B for the earned income credit, lines 1e, 2c and 3; \
            Instructions for Form IT-215, line 8",
)]
fn earned_business_income(
    business: In<BusinessIncome>,
    half: In<HalfSelfEmploymentTax>,
) -> Eval<Money> {
    let (business, half) = read_all!(business, half)?;
    Ok(business - half)
}

// The owner's half of the tax belongs to each of their businesses by what it was paid. Nothing says
// how to round the shares, so each line is in whole dollars and line 2 adds the lines.
#[rule(
    fact = business::QualifiedIncome,
    scope = Businesses,
    years = 2023..,
    cite = "Form 8995, line 1, column (c); Instructions for Form 8995, Determining Your Qualified Business Income; \
            26 CFR 1.199A-3(b)(1)(vi)",
)]
fn qualified_income(
    profit: In<business::Profit>,
    half: In<person::HalfSelfEmploymentTax>,
    paid: In<business::GrossIncome>,
    paid_to_all: In<person::BusinessGrossIncome>,
) -> Eval<Money> {
    let (profit, half, paid, paid_to_all) = read_all!(profit, half, paid, paid_to_all)?;
    // Nobody who was paid nothing owes the tax.
    let share = Rate::ratio(paid, paid_to_all, 8, Rounding::HalfUp).unwrap_or(Rate::ZERO);
    Ok(profit - (half * share).round(DOLLAR, Rounding::HalfUp))
}

#[rule(
    fact = business_cost::Listed,
    scope = businesses::Costs,
    years = 2023..,
    cite = "Schedule C (Form 1040), Part V; Instructions for Form 1040, Rounding Off to Whole Dollars",
)]
fn cost_listed(amount: In<costs::Amount>) -> Eval<Money> {
    Ok(amount.get()?.round(DOLLAR, Rounding::HalfUp))
}

#[rule(
    fact = needs::ScheduleC,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Schedule 1, line 3",
)]
fn needs_schedule_c(
    any: In<facts::HasSelfEmployment>,
    businesses: List<Businesses, businesses::Receipts>,
) -> Eval<bool> {
    Ok(any.get()? && businesses.count()? > 0)
}

#[rule(
    fact = needs::ScheduleSe,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Schedule SE (Form 1040), Who Must File Schedule SE",
)]
fn needs_schedule_se(tax: In<SelfEmploymentTax>) -> Eval<bool> {
    Ok(tax.get()? != Money::ZERO)
}

// Above the limit, Form 8995-A needs the wages and property of the business.
#[rule(
    fact = found::BusinessOverLimit,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 8995, Who Can Take the Deduction",
)]
fn business_over_limit(
    limit: Param<Form8995Limit>,
    status: In<FilingStatus>,
    qualified: In<QualifiedBusinessIncome>,
    income: In<IncomeBeforeBusinessDeduction>,
) -> Eval<bool> {
    if qualified.get()? <= Money::ZERO {
        return Ok(false);
    }
    let (limit, status, income) = read_all!(limit, status, income)?;
    Ok(income > limit(status))
}

outcomes! {
    BusinessCostKind {
        Advertising => ADVERTISING,
        Commissions => COMMISSIONS,
        ContractLabor => CONTRACT_LABOR,
        Insurance => INSURANCE,
        Professional => PROFESSIONAL,
        Office => OFFICE,
        Supplies => SUPPLIES,
        Taxes => TAXES,
        Travel => TRAVEL,
        Meals => DEDUCTIBLE_MEALS,
        Utilities => UTILITIES,
        EquipmentRent => EQUIPMENT_RENT,
        Rent => RENT,
        Repairs => REPAIRS,
        Interest => INTEREST,
        SomethingElse => OTHER_COSTS,
    }
}

pub const RULES: &[Rule] = &[
    GROSS_INCOME,
    CAR_COSTS,
    DEDUCTIBLE_MEALS,
    ADVERTISING,
    COMMISSIONS,
    CONTRACT_LABOR,
    INSURANCE,
    PROFESSIONAL,
    OFFICE,
    SUPPLIES,
    TAXES,
    TRAVEL,
    UTILITIES,
    EQUIPMENT_RENT,
    RENT,
    REPAIRS,
    INTEREST,
    OTHER_COSTS,
    TOTAL_COSTS,
    TENTATIVE_PROFIT,
    HOME_OFFICE,
    PROFIT,
    UNUSUAL_BUSINESS,
    BUSINESS_TIPS,
    HAS_SEVERAL_BUSINESSES,
    HAS_SEVERAL_HOME_OFFICES,
    BUSINESS_GROSS_INCOME,
    BUSINESS_LOSS,
    SELF_EMPLOYMENT_PROFIT,
    NET_SELF_EMPLOYMENT,
    UNCLEAR_SELF_EMPLOYMENT,
    TAXED_SELF_EMPLOYMENT,
    SOCIAL_SECURITY_PAY,
    SOCIAL_SECURITY_ROOM,
    SELF_EMPLOYMENT_SOCIAL_SECURITY,
    SELF_EMPLOYMENT_MEDICARE,
    SELF_EMPLOYMENT_TAX_OF_ONE,
    HALF_SELF_EMPLOYMENT_TAX_OF_ONE,
    BUSINESS_INCOME,
    ADDITIONAL_INCOME,
    SELF_EMPLOYMENT_TAX,
    HALF_SELF_EMPLOYMENT_TAX,
    EARNED_BUSINESS_INCOME,
    EARNED_INCOME,
    QUALIFIED_INCOME,
    COST_LISTED,
    NEEDS_SCHEDULE_C,
    NEEDS_SCHEDULE_SE,
    QUALIFIED_BUSINESS_INCOME,
    BUSINESS_OVER_LIMIT,
];

#[cfg(test)]
mod tests;
