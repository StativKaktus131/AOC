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

-- create corner coordinates
-- x and y is switched around. algorithm still works
local function create_coordinates(i, j, k) 
    return {
        {x = i, y = j + k},
        {x = i + k, y = j},
        {x = i + k, y = j + k}
    }
end


local size = #chars

if size ~= #chars[1] then
    error ("not square")
end

local squares = 0

for i = 1, size do
    for j = 1, size do
        if chars[i][j] == '#' then
            dbg("tree at " .. i .. ", " .. j)
            
            for k = 1, math.min(size - i, size - j) do
                local trees = 1
                dbg("k is " .. k)

                -- incremental check to debug coordinates. could be done (probably more efficiently) with a boolean check or using break
                for _, coordinates in pairs(create_coordinates(i, j, k)) do
                    if chars[coordinates.x][coordinates.y] == '#' then
                        trees = trees + 1
                        dbg("trees is now " .. trees .. " [coordinates: x: " .. coordinates.x .. " y: " .. coordinates.y .. "]")
                    end
                end

                if trees == 4 then
                    squares = squares + 1
                end

            end

            dbg("")
        end
    end
end

print("the total number of squares is [" .. squares .. "]")