#pragma once

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define TRUE 1
#define FALSE 0
typedef uint8_t bool;

typedef struct
{
    char** content;
    size_t size;
} lines;


lines* create_lines_obj(char** content, size_t size)
{
    lines* ret = (lines*) malloc(sizeof(lines));
    ret->content = content;
    ret->size = size;
    return ret;
}


char* read_file(const char* path, bool skip_new_line)
{
    FILE* fptr = fopen(path, "r");

    if (!fptr)
    {
        fprintf(stderr, "file: (%s) not found!\n", path);
        return NULL;
    }

    char c;
    int length = 0;
    static char* complete_content_buffer = NULL;

    while ((c = fgetc(fptr)) != EOF)
    {
        if (skip_new_line && c == '\n')
            continue;
        
        length++;
        complete_content_buffer = (char*) realloc(complete_content_buffer, length);
        complete_content_buffer[length - 1] = c;
    }

    fclose(fptr);
    return complete_content_buffer;
}

void free_lines(lines* lines)
{
    for (size_t i = 0; i < lines->size; i++)
        free(lines->content[i]);
    free(lines->content);
    free(lines);
}


lines* read_file_as_lines(const char* path)
{
    FILE* fptr = fopen(path, "r");

    if (!fptr)
    {
        fprintf(stderr, "file: (%s) not found!\n", path);
        return NULL;
    }

    int c;
    int length = 0;
    size_t n_lines = 0;
    char** line_content_buffer = NULL;
    char* buf = NULL;

    while (1)
    {
        c = fgetc(fptr);

        if (c == '\n' || c == EOF)
        {
            n_lines++;
            line_content_buffer = (char**) realloc(line_content_buffer, sizeof(char*) * n_lines);
            line_content_buffer[n_lines - 1] = (char*) malloc(length + 1);
            strncpy(line_content_buffer[n_lines - 1], buf, length);
            line_content_buffer[n_lines - 1][length] = '\0';
            length = 0;
            
            if (c == EOF)
                break;
            else
                continue;
        }

        length++;
        buf = (char*) realloc(buf, length);
        buf[length - 1] = c;

    }

    free(buf);
    fclose(fptr);

    return create_lines_obj(line_content_buffer, n_lines);
}