#include "reader.hpp"

int main()
{
    read_file("input.txt");

    int indices[1000];
    for (int i = 0; i < 1000; i++)
        indices[i] = 1000000;
    
    for (auto line : lines) 
    {
        int idx = std::stoi(line);
        if (indices[idx] == 1000000)
            indices[idx] = 0;

        indices[idx]++;
    }

    int min_i = 0;
    int result = 1;

    for (int k = 0; k < 3; k++)
    {
        for (int i = 0; i < 1000; i++)
        {
            if (indices[i] < indices[min_i])
                min_i = i;
        }
        result *= min_i;
        indices[min_i] = 1000000;
    }

    std::cout << "RESULT: [" << result << "]" << '\n';
}