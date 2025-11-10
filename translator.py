import argparse
import os
from openai import OpenAI

client = OpenAI()

def get_test_case(path):
    with open(path, 'r') as file:
        return file.read()

def parse_output(translated_test_case):
    reasoning_start = translated_test_case.find("```rust")
    reasoning = translated_test_case[:reasoning_start].strip() if reasoning_start != -1 else translated_test_case.strip()

    code_start = reasoning_start + len("```rust") if reasoning_start != -1 else -1
    code_end = translated_test_case.find("```", code_start)
    code = translated_test_case[code_start:code_end].strip() if code_start != -1 and code_end != -1 else ""

    return reasoning, code

def translate_test_case(test_case):
    response = client.responses.create(
        model="gpt-5-nano",
        input=f"""
        You are a helpful assistant that translates unsafe Rust code to safe Rust code.
        The input code can have multiple sources of unsafety, and does not follow Rust's idiomatic conventions.
        Your job is to translate the code to safe and idiomatic Rust code.

        The output should be your reasoning for the translation, and the safe and idiomatic Rust code.

        # INPUT INFORMATION
        
        The input is code that has been translated from C to Rust using the `c2rust` tool.

        # OUTPUT FORMAT
        <reasoning>

        ```rust
        <safe and idiomatic Rust code>
        ```

        # EXAMPLES
        The following are examples of unsafe Rust code that have been transformed to safe and idiomatic Rust code by you.

        --- EXAMPLE 1 ---
        # INPUT
        struct frac {{ num: i32, den: i32 }}
        unsafe fn frac_to_int(f: *mut frac, res: *mut i32) -> i32 {{
            if (*f).den == 0 {{ return -1; }}
            *res = (*f).num / (*f).den; return 0; 
        }}

        # OUTPUT
        Rather than using a pointer to a struct, we can use a reference to a struct.
        Rather than returning an error code, we can return an Option<i32> to indicate that the division may fail.
        This is more idiomatic Rust, and it is more safe.
        
        ```rust
        struct frac {{ num: i32, den: i32 }}
        fn frac_to_int(f: &frac) -> Option<i32> {{
            if (*f).den == 0 {{ return None; }}
            return Some((*f).num / (*f).den); 
        }}
        ```

        --- END OF EXAMPLES ---

        # INPUT
        {test_case}

        # OUTPUT
    """
    )

    return response.output_text

def main():
    parser = argparse.ArgumentParser(description="Translate a test case file.")
    parser.add_argument('input_path', help="Path to the input test case file")
    args = parser.parse_args()
    input_path = args.input_path

    # "input_path" will look like 'test_cases/006_static_alias/translated_rust/src/lib.rs'
    # So, output_folder should be 'test_cases/006_static_alias/transformed_rust'
    if "translated_rust" in input_path:
        output_folder = os.path.join(input_path.split("translated_rust")[0], "transformed_rust")
        os.makedirs(output_folder, exist_ok=True)
    else:
        print(f"Warning: Could not find 'translated_rust' in {input_path}")
        output_folder = ""
    
    output_code_path = os.path.join(output_folder, "main.rs")
    output_reasoning_path = os.path.join(output_folder, "reasoning.txt")

    # Get the test case and translate it
    test_case = get_test_case(input_path)
    translated_test_case = translate_test_case(test_case)
    reasoning, code = parse_output(translated_test_case)

    with open(output_code_path, 'w') as file:
        file.write(code)
    with open(output_reasoning_path, 'w') as file:
        file.write(reasoning)

if __name__ == "__main__":
    main()