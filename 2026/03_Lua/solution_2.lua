DEBUG = false

-- assume file exists. read file contents to char table

local chars = {}
for line in io.lines("input.txt") do
    table.insert(chars, {})
    for char in line:gmatch(".") do
        table.insert(chars[#chars], char)
    end
end


-- print debug function
local function dbg(s)
    if DEBUG then
        print(s)
    end
end

local function at(x, y)
    if x > #chars or y > #chars[1] or x < 1 or y < 1 then
        return "."
    end

    return chars[y][x]
end


local size = #chars

if size ~= #chars[1] then
    error ("not square")
end

local squares = 0

-- this worked first try ... don't ask me
for i = 1, size - 1 do
    for j = 1, size do
        if at(i, j) == '#' then
            for ii = i + 1, size do
                for jj = j, size do
                    if at(ii, jj) == '#' then
                        local offset = {x = ii - i, y = jj - j}
                        local is_square = true

                        if at(i - offset.y, j + offset.x) ~= '#' then
                            is_square = false
                        end
                        if at(ii - offset.y, jj + offset.x) ~= '#' then
                            is_square = false
                        end

                        if is_square then
                            squares = squares + 1
                        end
                    end
                end
            end
        end
    end
end

print("the total number of squares is [" .. squares .. "]")