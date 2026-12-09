use std::fs;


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
    fn new() -> Self {
        Calculator {
            number: 0
        }
    }

    fn ac(&mut self) {
        self.number = 0;
    }

    fn run_instruction(&mut self, instruction: &str) {
        let instruction = get_instruction(instruction);

        match instruction.instruction_type {
            
            InstructionType::Blank => {
                if self.number == 0 {
                    self.number = instruction.numerical_value;
                    return;
                }

                self.number = self.number * 10 + instruction.numerical_value;
            },

            InstructionType::Times => {
                self.number *= instruction.numerical_value;
            },

            InstructionType::Divide => {
                self.number /= instruction.numerical_value;
            },

            InstructionType::Override => {
                let mut num_as_str = self.number.to_string();
                num_as_str = num_as_str.replace(instruction.delimeters[0].as_str(), instruction.delimeters[1].as_str());
                self.number = num_as_str.parse::<i64>().unwrap();
            },

            InstructionType::Bksp => {
                self.number /= 10;
            },

            InstructionType::Oct => {
                self.number = format!("{:o}", self.number).parse::<i64>().unwrap();
            }
        }
    }
}


pub fn solution() {
    let content = fs::read_to_string("res/input.txt")
        .expect("not able to read the file")
        .replace("[", "")
        .replace("]", "");
    
    let split_content: Vec<&str> = content.split(" ").collect();

    let mut calc = Calculator::new();
    let mut sum = 0;
    let mut numbers: Vec<i64> = vec![];

    for i1 in 0 .. split_content.len() {
        let instr1 = split_content[i1];
        calc.run_instruction(instr1);

        if !numbers.contains(&calc.number) {
            numbers.push(calc.number);
            sum += calc.number;
        }

        calc.ac();

        for i2 in 0 .. split_content.len() {
            let instr2 = split_content[i2];
            calc.run_instruction(instr1);
            calc.run_instruction(instr2);

            if !numbers.contains(&calc.number) {
                numbers.push(calc.number);
                sum += calc.number;
            }

            calc.ac();


            for i3 in 0 .. split_content.len() {
                let instr3 = split_content[i3];
                calc.run_instruction(instr1);
                calc.run_instruction(instr2);
                calc.run_instruction(instr3);


                if !numbers.contains(&calc.number) {
                    numbers.push(calc.number);
                    sum += calc.number;
                }

                calc.ac();
            }
        }

    }

    println!("{}", sum);
}
