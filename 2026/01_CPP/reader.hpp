#pragma once

#include <iostream>
#include <fstream>
#include <string>

std::vector<std::string> lines;

int read_file(std::string path)
{
    std::ifstream file(path);

    if (!file.is_open()) 
    {
        std::cerr << "Error opening the file!" << '\n';
        return 1;
    }

    std::string s;
    while (std::getline(file, s))
        lines.push_back(s);
    
    file.close();

    return 0;
}