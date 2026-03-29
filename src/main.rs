#[derive(Debug)]

struct Renthouse {
    name: String,
    facilities: Vec<Facility>,
    theme: String,
    average_monthly_cost: i32,
}

impl Renthouse {

    fn facilities_matching(&self, prefer: &PreferRenthouse) -> bool {
         let mut facilities_user_prefer = prefer.facilities.iter();
                    while let Some(value) = facilities_user_prefer.next() {
                        let mut desire_facilities = false;
                        for facility in &self.facilities {
                            if value == facility {
                                desire_facilities = true;
                                break;
                            }
                        }
                        if !desire_facilities {
                            return false;
                        }
                    }
                    return true;
    }

    fn matching_all(&self, prefer: &PreferRenthouse) -> bool {
        if self.average_monthly_cost > prefer.budget_user {
            return false;
        }  else if self.facilities.len() == 0 && prefer.facilities.len() > 0 {
            return false;
        } else {
           return self.facilities_matching(prefer)
        }
        
    }

    pub fn matching(&self, prefer: &PreferRenthouse) -> bool {
        if let Some(value) = prefer.renthouse_theme.as_ref() {
            if value != &self.theme {
                return false;
            } else {
                self.matching_all(prefer)
            }
        } else {
            self.matching_all(prefer)
        }
    }
}

#[derive(Debug, PartialEq)]
enum Facility {
    Parking,
    Kitchen,
    Laundry,
    Ac,
    NonAc,
}

#[derive(Debug)]
struct PreferRenthouse<'a> {
    person_name: String,
    renthouse_theme: Option<String>,
    budget_user: i32,
    facilities: Vec<Facility>,
    result: Vec<&'a Renthouse>,
}

impl<'a> PreferRenthouse<'a> {
    pub fn find(&mut self, renthouses: &Vec<&'a Renthouse>) {
        for &renthouse in renthouses {
            if renthouse.matching(self) {
                self.result.push(renthouse);
            }
        }
    }

    pub fn search_result(&self) -> Option<&Vec<&Renthouse>> {
        if self.result.len() > 0 {
            return Some(&self.result);
        }
        None
    }
}

fn main() {

    // without realizing if we write this code it's pattern
    // which is rust compiler compare the pattern with expression
    // if match rust will compile it
    // and if doesn't it will be compile error
    // let (x, y, _) = (1,2,3);
    // println!("{} {}", x, y);


    
    // let &y = x;
}
