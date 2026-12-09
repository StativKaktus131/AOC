use std::fs;
use std::collections::{HashSet, VecDeque};


#[derive(Debug)]
enum InstructionType { Blank, Times, Divide, Override, Oct, Bksp }

#[derive(Debug)]
struct Instruction {
    instruction_type: InstructionType,
    numerical_value: i64,
    delimeters: Vec<String>
}

impl Instruction {
    fn new(instruction_type: InstructionType, numerical_value: Option<i64>, delimeters: Option<Vec<String>>) -> Self {
        Self {
            instruction_type: instruction_type,
            numerical_value: numerical_value.unwrap_or_default(),
            delimeters: delimeters.unwrap_or_default()
        }
    }
}



fn get_instruction(instruction: &str) -> Instruction {
    if instruction == "oct" {
        return Instruction::new(InstructionType::Oct, None, None);
    }
    else if instruction == "bksp" {
        return Instruction::new(InstructionType::Bksp, None, None);
    }
    else if instruction.contains("->") {
        let spl: Vec<&str> = instruction.split("->").collect();
        return Instruction::new(InstructionType::Override, None, Some(vec![spl[0].to_string(), spl[1].to_string()]));
    }

    let value: i64;

    if instruction.starts_with("*") {
        value = instruction[1..].parse::<i64>().unwrap();
        return Instruction::new(InstructionType::Times, Some(value), None);
    }
    else if instruction.starts_with("/") {
        value = instruction[1..].parse::<i64>().unwrap();
        return Instruction::new(InstructionType::Divide, Some(value), None);
    }

    value = instruction.parse::<i64>().unwrap();
        return Instruction::new(InstructionType::Blank, Some(value), None);
}


struct Calculator {
    number: i64
}

impl Calculator {
    fn new(num: i64) -> Self {
        Calculator {
            number: num
        }
    }

    fn ac(&mut self) {
        self.number = 0;
    }

    fn try_result(&mut self, num: i64) {
        let digits = ((num as f64).log10().floor() as i64) + 1;
        if digits <= 4 {
            self.number = num;
        }
    }

    fn run_instruction(&mut self, instruction: &str) {
        let instruction = get_instruction(instruction);

        match instruction.instruction_type {
            
            InstructionType::Blank => {
                self.try_result(self.number * 10 + instruction.numerical_value);
            },

            InstructionType::Times => {
                self.try_result(self.number * instruction.numerical_value);
            },

            InstructionType::Divide => {
                self.try_result(self.number / instruction.numerical_value);
            },

            InstructionType::Override => {
                let mut num_as_str = self.number.to_string();
                num_as_str = num_as_str.replace(instruction.delimeters[0].as_str(), instruction.delimeters[1].as_str());
                self.try_result(num_as_str.parse::<i64>().unwrap());
            },

            InstructionType::Bksp => {
                self.try_result(self.number / 10);
            },

            InstructionType::Oct => {
                self.try_result(format!("{:o}", self.number).parse::<i64>().unwrap());
            }
        }
    }
}


fn reachable_sum(buttons: &[&str]) -> i64 {
    let mut seen = HashSet::from([0_i64]);
    let mut queue = VecDeque::from([0_i64]);

    while let Some(value) = queue.pop_front() {
        for &button in buttons {
            let mut calc = Calculator::new(value);
            calc.run_instruction(button);

            if seen.insert(calc.number) {
                queue.push_back(calc.number);
            }
        }
    }

    seen.iter().sum()
}

pub fn solution() {
    let content = fs::read_to_string("res/input.txt")
        .expect("not able to read the file")
        .replace("[", "")
        .replace("]", "");
    
    let split_content: Vec<&str> = content.split(" ").collect();

    println!("{}", reachable_sum(&split_content));
}
