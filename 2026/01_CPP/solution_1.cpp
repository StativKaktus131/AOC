#include "reader.hpp"

int main()
{
    read_file("input.txt");

    int indices[1000];
    for (int i = 0; i < 1000; i++)
        indices[i] = 0;
    
    for (auto line : lines) 
        indices[std::stoi(line)]++;

    int max_i = 0;
    int result = 1;
    
    for (int k = 0; k < 3; k++)
    {
        for (int i = 0; i < 1000; i++)
        {
            if (indices[i] > indices[max_i])
                max_i = i;
        }

        result *= max_i;
        indices[max_i] = 0;
    }

    std::cout << "RESULT: [" << result << "]" << '\n';
}