# langtonant
Rust Course Final Project: Implementing Langton's Ant in accordance with the project's expected theme of "Emergent Behavior". 


Callie Reimann: Langton's Anthill 

This project is a simulator for Langton's ant, the cellular automata which provides a list of rules to an ant and lets it walk around on the board. It doesn't require any arguments - instead, all of the parameters for the simulation get provided through a io 'conversation' in which the code asks you to input the various parameters, and tells you what the proper inputs are. After you've given enough information to create the board, it'll print it, and then ask you where you want to put up to three ants.


To build the project, simply run "cargo build" while both lib.rs and main.rs are in the src folder. To run it, just do 'cargo run'. The code doesn't require any arguments passed to it, it'll do all of its user interaction after starting up. Note: Once you decide not to add an ant when it asks you to add an ant, it will automatically decline any future ants. So, if you say you don't want to add the first ant, the code will just display an empty board for however many cycles you tell it to. There's nothing stopping you other than the fact that it will be very very boring. 

--------------------------
Operational Example
-----------------------------
(Note: This example was taken before I raised the maximum board size, added the option to add multiple ants, and increased the maximum cycle count to 100_000.)

(Second Note: This apparently looks pretty illegible when read using the .md formatting, since in .md apparently separating two lines of text with a \n does not actually mean "I want these to be on two separate lines when you display it". So, all of the text prompts and responses got balled together into a paragraph chunk, and the langton boards also got messed up. To fix this, I've artificially added extra newlines to make everything look right, but this has made the langton boards look really stretched vertically. Sorry! I don't really have any good ways of fixing that.)  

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

-

⬜⬜⬜⬜⬜

⬜⬜⬛🔽⬜

⬜⬜⬜⬜⬜

⬜⬜⬜⬜⬜

⬜⬜⬜⬜⬜

-

⬜⬜⬜⬜⬜

⬜⬜⬛⬛⬜

⬜⬜⬜◀️ ⬜

⬜⬜⬜⬜⬜

⬜⬜⬜⬜⬜


-


⬜⬜⬜⬜⬜

⬜⬜⬛⬛⬜

⬜⬜🔼⬛⬜

⬜⬜⬜⬜⬜

⬜⬜⬜⬜⬜

-


⬜⬜⬜⬜⬜

⬜⬜◀️ ⬛⬜

⬜⬜⬛⬛⬜

⬜⬜⬜⬜⬜

⬜⬜⬜⬜⬜



----------------------------------------------
Important Note 
-------------------------------------
Please note: The reason why the right and left arrows have that space when printed in this document is that for some reason they're represented as both single-width and double-width characters. When printed in the terminal, that space makes sure everything's aligned - without it, the tile next to it clips halfway into the arrow. However, it means that when I paste it somewhere where the arrow tiles behave as double-width, it disrupts the pattern in the other direction. I have no solution for this, as every single left-right arrow pair I tested had the same issue. My guess is that it's something to do with how codewise they're represented using two codepoints?

--------------------------------------------
Problems and What I Learned
-----------------------------------------

I had a lot of problems wrestling with the borrow checker at first. I'm so used to saying "for every row in this, for every column in this" due to Python, and Rust is fine with that up until the moment you try to mutate it, since it's already borrowed into the for-loop structure. In general, getting the rows and columns working right was the majority of my issue with this system - I did all my testing at first with square boards, which meant that I was completely oblivious to the fact that it would swap the height and width, and separately the ants were having their row and column swapped. Both of these swaps together meant that the ants looked like they were going to the right place, on a square board, but once I tested it with a board of width 20 and height 1, the issue became immediately apparent, as the ants were being placed out of bounds and throwing errors. 

Also, at first I wanted to represent the colors of the board using an enum, but when I realized that I'd have to manually go through each step just like the "direction -> direction" logic, I decided against it. So now the colors are just a number that gets matched against.

While there weren't any groundbreaking things I learned while working on this project, I feel a lot more comfortable with Rust now that I've had the opportunity to play around with it like this. I now feel pretty sure that for most purposes, if there's something that I need to get done, I could think of a way to do it in Rust without too much issue.

-------------------------------------------------------------------------------------------------------------
Credit and Contributions
----------------------------------------------------------

First, the basic structure of BoardError and the Display implementation thereof is derived strongly from the Chomp homework assignment written by Bart Massey. In addition, it was a suggestion from Bart that led me to change my board style so that if an ant would step off the edge, it instead wraps around. I gotta say thank you for that, because the modulo arithmetic to just make the ant snap to the other side of the board is so much easier than the previous "if you just stepped off the board, then the ant becomes None, and you report a special "ant dead" error that the outer loop matches against in order to avoid halting entirely as long as there's at least one ant still alive"... It was a huge hassle, and now I don't have to deal with any of that. 

Next, there's a line of code that was copied from StackOverflow directly, that being lib.rs line 302. I have a comment pointing to the original post right next to that line, but it deserves mentioning here as well. That line blanks out the terminal when the gameloop begins, though it doesn't clear the history or anything, it just posts a lot of empty newlines in order to clear off the text from the setup engine. I found this by searching for "How to clear the terminal in Rust". In particular, the author of that line of code is StackOverflow user 'minghan', though their comment was edited by a user named 'Shepmaster' and I do not know if this edit included the portion that I copied.

No AI was used for this project, neither for the code nor for the ideas nor for the writeup. Everything here, other than that which I have already credited to others, was written by my own keyboard personally. 

This project is released under the Apache 2.0 License, along with the MIT license. If these two licenses are somehow found to be in conflict with each other, I give precedence to the MIT license for all purposes and all individuals. 
