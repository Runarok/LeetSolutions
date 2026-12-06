
class Solution:
    def validArrangement(self, pairs: list[list[int]]) -> list[list[int]]:

        from collections import defaultdict

        # Adjacency list:
        # graph[u] stores all the destinations v
        # for every directed edge u -> v.
        graph = defaultdict(list)

        # Store the in-degree and out-degree of every node.
        indegree = defaultdict(int)
        outdegree = defaultdict(int)

        # Build the directed graph.
        for start, end in pairs:

            # Add an edge from start to end.
            graph[start].append(end)

            # Update the out-degree of start.
            outdegree[start] += 1

            # Update the in-degree of end.
            indegree[end] += 1

        # Find the correct starting node for the Eulerian path.
        #
        # If a node has:
        # out-degree = in-degree + 1
        #
        # It must be the starting node.
        #
        # If no such node exists, the graph has an Eulerian circuit.
        # In that case, we can start from any node with outgoing edges.

        start_node = pairs[0][0]

        for node in outdegree:

            if outdegree[node] - indegree[node] == 1:

                start_node = node
                break

        # This list will store the final Eulerian path.
        result = []

        # Iterative DFS using a stack.
        #
        # Start from the selected starting node.
        stack = [start_node]

        # Continue until all reachable edges are processed.
        while stack:

            # Get the current node.
            node = stack[-1]

            # If this node still has unused outgoing edges,
            # take one edge and move to its destination.
            if graph[node]:

                # Remove one outgoing edge.
                # pop() ensures that each edge is used only once.
                next_node = graph[node].pop()

                # Move to the next node.
                stack.append(next_node)

            else:

                # If there are no more outgoing edges,
                # we cannot go further from this node.
                #
                # Add it to the result while backtracking.
                result.append(stack.pop())

        # The nodes are currently in reverse order.
        # Reverse them to get the correct Eulerian path.
        result.reverse()

        # Convert the node sequence back into pairs.
        #
        # For example:
        # [11, 9, 4, 5, 1]
        #
        # Becomes:
        # [[11, 9], [9, 4], [4, 5], [5, 1]]

        answer = []

        for i in range(len(result) - 1):

            answer.append([result[i], result[i + 1]])

        return answer
