#include "reader.h"
#include <math.h>


bool check_valid(char* line, int k)
{
    int line_len = strlen(line);
    bool valid = TRUE;

    char c = 0;
    int bounds = (int) ceil(((float) line_len) / k);

    // printf("Line len: %d\n", line_len);
    // printf("line len / k: %d\n", bounds);
    // printf("k: %d\n\n", k);

    for (int off = 0; off < k; off++)
    {
        // reset character buffer
        c = 0;


        for (int i = 0; i < bounds; i++)
        {
            // if out of bounds, ignore
            if (off + i * k >= line_len)
                continue;
            
            char sample_char = line[(off + i * k)];

            // printf("sample char idx: %d\n", off + i * k);
            // printf("Comparing character: %c (%d) <-> %c (%d)\n", c, c, sample_char, sample_char);

            // if buffer is empty set it to sample character no matter what it is
            if (c == 0)
            {
                c = sample_char;
                // printf("setting c to '%c'\n", c);
                continue;
            }

            // if the character is '?' ignore the check
            if (sample_char == '?')
                continue;
            
            // if c is '?' override it with the unique color
            if (c == '?')
            {
                c = sample_char;
                // printf("c was '?', now it's '%c'\n", c);
                continue;
            }

            // if more than two unique characters in one place, then window is not valid
            if (sample_char != c)
                valid = FALSE;
        }
        // printf("valid right now: %s\n\n", valid ? "true" : "false");
    }

    // printf("%.*s <-> %.*s, valid: [%d]\n", k, segment, k, &segment[k], valid);
    return valid;
}


// there must be at least the number of unique colors in the repeating pattern
int get_min_line_len(char* line)
{
    char* unique_colors = NULL;
    int n = 0;
    for (int i = 0; i < strlen(line); i++)
    {
        if (line[i] == '?')
            continue;
        
        bool contains = FALSE;
        for (int j = 0; j < n; j++)
            if (unique_colors[j] == line[i])
                contains = TRUE;
        
        if (contains)
            continue;
        
        n++;
        unique_colors = (char*) realloc(unique_colors, n);
        unique_colors[n - 1] = line[i];
    }
    if (!unique_colors)
        return 1;

    free(unique_colors);

    return n;
}


int get_shortest_sequence(char* line)
{
    if (line == NULL)
        return 0;
    
    int line_len = strlen(line);
    int min_line_len = get_min_line_len(line);
    // printf("min line len: %d\n", min_line_len);
    for (int k = min_line_len; k <= line_len; k++)
    {
        if (check_valid(line, k))
            return k;
    }
    
    return 0;
}



int main()
{
    // this was way too easy
    char* content = read_file("input.txt", TRUE);
    int sq = get_shortest_sequence(content);
    printf("shortest sequence is: [%d]\n", sq);
}