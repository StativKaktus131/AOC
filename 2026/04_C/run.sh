FILE=""
if [[ $1 -eq 1 ]]
then
    FILE="solution_1.c"
else
    FILE="solution_2.c"
fi

gcc $FILE -o app
./app
rm app