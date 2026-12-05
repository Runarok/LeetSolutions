
class Solution:
    def resultingString(self, s: str) -> str:

        # Stack to store characters that have not been removed
        stack = []

        # Traverse each character in the given string
        for ch in s:

            # Check if the stack is not empty
            # and the current character is consecutive
            # to the last character in the stack
            if stack:

                # Get the ASCII values of both characters
                a = ord(stack[-1])
                b = ord(ch)

                # Check if the characters are consecutive
                # Case 1: Normal consecutive characters
                # Example: a and b, c and d
                #
                # Case 2: Circular consecutive characters
                # Example: a and z
                if abs(a - b) == 1 or abs(a - b) == 25:

                    # Remove the last character from the stack
                    # This removes the adjacent pair
                    stack.pop()

                    # Do not add the current character
                    # because both characters are removed

                else:

                    # Characters are not consecutive
                    # So add the current character to the stack
                    stack.append(ch)

            else:

                # If the stack is empty, simply add the character
                stack.append(ch)

        # Convert the remaining stack into a string
        return ''.join(stack)
