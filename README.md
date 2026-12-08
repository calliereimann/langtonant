# langtonant
Rust Course Final Project: Implementing Langton's Ant in accordance with the project's expected theme of "Emergent Behavior". 


Callie Reimann: Langton's Anthill 

This project is a simulator for Langton's ant, the cellular automata which provides a list of rules to an ant and lets it walk around on the board. It doesn't require any arguments - instead, all of the parameters for the simulation get provided through a io 'conversation' in which the code asks you to input the various parameters, and tells you what the proper inputs are. After you've given enough information to create the board, it'll print it, and then ask you where you want to put the ant. (The Only reason why I don't allow you to have multiple ants is that I don't have any sprites which could be used to display them. If I had good multi-arrow emoticons, then you could have up to three ants per board.)


To build the project, simply run "cargo build" while both lib.rs and main.rs are in the src folder. To run it, just do 'cargo run'. The code doesn't require any arguments passed to it, it'll do all of its user interaction after starting up. 


Operational Example: 

Welcome to the Langton's Ant simulator. How wide would you like the board to be?
The maximum value is 20.
5
And how tall would you like the board to be?
The maximum value is 20.
5
What movement pattern would you like?
The maximum length is 7.
Accepted characters are: 'R', 'L', and 'F'.
rlf



















⬜⬜⬜⬜⬜
⬜⬜⬜⬜⬜
⬜⬜⬜⬜⬜
⬜⬜⬜⬜⬜
⬜⬜⬜⬜⬜

This is the board. On what row would you like to place the ant?
(This uses 0-indexing.)
The maximum value is 4.
2
And what column would you like the ant to be?
The maximum value is 4.
2
Which direction would you like it to face?
You may choose 'Right', 'Up', 'Down', or 'Left'.
(This is not case-sensitive.)
(If your input is invalid, it will default to Up.)
up



















⬜⬜⬜⬜⬜
⬜⬜⬜⬜⬜
⬜⬜🔼⬜⬜
⬜⬜⬜⬜⬜
⬜⬜⬜⬜⬜

How many steps of the game do you want?
The maximum value is 10000.
5
Finally, how many milliseconds per game step would you like?
(If you put a large number of cycles, I suggest a small number here.)
The maximum value is 2000.
500

⬜⬜⬜⬜⬜
⬜⬜▶️ ⬜⬜
⬜⬜⬜⬜⬜
⬜⬜⬜⬜⬜
⬜⬜⬜⬜⬜

⬜⬜⬜⬜⬜
⬜⬜⬛🔽⬜
⬜⬜⬜⬜⬜
⬜⬜⬜⬜⬜
⬜⬜⬜⬜⬜

⬜⬜⬜⬜⬜
⬜⬜⬛⬛⬜
⬜⬜⬜◀️ ⬜
⬜⬜⬜⬜⬜
⬜⬜⬜⬜⬜


⬜⬜⬜⬜⬜
⬜⬜⬛⬛⬜
⬜⬜🔼⬛⬜
⬜⬜⬜⬜⬜
⬜⬜⬜⬜⬜


⬜⬜⬜⬜⬜
⬜⬜◀️ ⬛⬜
⬜⬜⬛⬛⬜
⬜⬜⬜⬜⬜
⬜⬜⬜⬜⬜

----------------------------------------------
Please note: The reason why the right and left arrows have that space when printed in this document is that for some reason they're represented as both single-width and double-width characters. When printed in the terminal, that space makes sure everything's aligned - without it, the tile next to it clips halfway into the arrow. However, it means that when I paste it somewhere where the arrow tiles behave as double-width, it disrupts the pattern in the other direction. I have no solution for this, as every single left-right arrow pair I tested had the same issue. My guess is that it's something to do with how codewise they're represented using two codepoints?


I had a lot of problems wrestling with the borrow checker at first. I'm so used to saying "for every row in this, for every column in this" due to Python, and Rust is fine with that up until the moment you try to mutate it, since it's already borrowed into the for-loop structure. In general, getting the rows and columns working right was the majority of my issue with this system - I did all my testing at first with square boards, which meant that I was completely oblivious to the fact that it would swap the height and width, and separately the ants were having their row and column swapped. Both of these swaps together meant that the ants looked like they were going to the right place, on a square board, but once I tested it with a board of width 20 and height 1, the issue became immediately apparent, as the ants were being placed out of bounds and throwing errors. 

Also, at first I wanted to represent the colors of the board using an enum, but when I realized that I'd have to manually go through each step just like the "direction -> direction" logic, I decided against it. So now the colors are just a number that gets matched against.

While there weren't any groundbreaking things I learned while working on this project, I feel a lot more comfortable with Rust now that I've had the opportunity to play around with it like this. I now feel pretty sure that for most purposes, if there's something that I need to get done, I could think of a way to do it in Rust without too much issue. After a while, it started to feel almost intuitive,  

-----------------------------------------------------



