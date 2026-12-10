# open and read file
file = open("input.txt", "r")
lines = file.readlines()
file.close()

connections = []


# append a connection and create if none exists yet
def try_append(key, value):
    contains_idx = -1
    for i, connection in enumerate(connections):
        if connection["key"] == key:
            contains_idx = i
            break

    if contains_idx < 0:
        connections.append({"key": key, "values": [value]})
    else:
        connections[contains_idx]["values"].append(value)


def find_node(key):
    return connections_by_key[key]


def calculate_distances(corner):
    distances = []
    seen = {corner["key"]}
    current_neighbors = corner["values"]
    depth = 1

    for node in current_neighbors:
        seen.add(node)

    while current_neighbors:
        next_neighbors = []

        for node in current_neighbors:
            distances.append((node, depth))

            for next_node in find_node(node)["values"]:
                if next_node not in seen:
                    seen.add(next_node)
                    next_neighbors.append(next_node)

        current_neighbors = next_neighbors
        depth += 1

    return distances






# turn connection list into connections net with all interlinked connections
for line in lines:

    side_split = line.split('-')

    connector = int(side_split[0])

    for connection_str in side_split[1].split(','):
        connection = int(connection_str)
        try_append(connection, connector)
        try_append(connector, connection)

connections_by_key = {connection["key"]: connection for connection in connections}



# find first two corners
corners = []
corner_distances = []

for connection in connections:
    if len(connection["values"]) == 2:
        corners.append(connection)



for corner in corners:
    distances = calculate_distances(corner)
    corner_distances.append(distances)



least_dist = -1
least_dist_idx = 0

for i in range(1, len(corners)):
    distance = 0
    for dist in corner_distances[i]:
        if dist[0] == corners[0]["key"]:
            distance = dist[1]
            break
    
    if least_dist == -1 or distance < least_dist:
        least_dist_idx = i
        least_dist = distance


middle_node = 0

for dist in corner_distances[least_dist_idx]:
    if dist in corner_distances[0] and dist[0] != corners[0]["key"] and dist[0] != corners[least_dist_idx]["key"] and dist[1] == least_dist:
        middle_node = dist[0]
        break



print(f"the middle node is: [{middle_node}]")