# About Pull Request

This repository is read-only, so Pull Request is not accepted. Thank you for your understanding.

# Caution

If you use this software for commercial, you must pay fees to NVIDIA.

# Capella

Capella is a shogi engine framework, written by Rust.

Shogi is game like chess.

## Source Code Explanation

(1) analyze.rs : Functions for analyzing records.

(2) atkop.rs : Functions of piece attacks.

(3) attacks.rs : Functions of piece attack tables.

(4) bitboard.rs : Function of bit board initializer.

(5) board.rs : Functions of shogi board.

(6) class.rs : A function and constants for labels used in Policy Network. 

(7) color.rs : Constants of colors.

(8) common.rs : Common constants.

(9) csa.rs : Functions of CSA format.

(10) data.rs : Funtions of reading record data.

(11) directions.rs : Constants of move directions.

(12) env.rs : Functions of setting backend environments of neural network models.

(13) feature.rs : Functionf of making feature vectors for using neural network.

(14) genmoves.rs : Functions for generating moves.

(15) hash.rs : Functions of hash values.

(16) inout.rs : Funtions of reading record data.

(17) main.rs : Entry point of this software.

(18) map.rs : Common map data.

(19) mate.rs : Functions of mate search.

(20) mate1ply.rs : Function for mate in one ply.

(21) mcts.rs : Functions for Monte Carlo Tree Search.

(22) model.rs : Functions for sample CNN model.

(23) move.rs : Functions for moves.

(24) node.rs : Functions for nodes for Monte Carlo Tree Search.

(25) piece.rs : Constants of pieces.

(26) piecetable.rs : Constants of piece tables for generating check moves from near eight squares of opponent king.

(27) record.rs : Initializer for record object.

(28) sfen.rs : Functions for SFEN.

(29) sort.rs : Functions for move ordering.

(30) test0.rs : Functions for tests.

(31) test1.rs : Functions for learning with Burn. This module is not unfinished.

(32) tt.rs : Functions for transposition table.

## Convolutional Neural Network

Convolutional Neural Network is composed of Policy Network and Value Network. Policy Network predicts best move of current position. Value Network evaluates current position.

### Input Features of Neural Network

(1) position of pieces

(2) hand pieces

(3) turn

### Output Labels of Policy Neural Network

(1) position of move to

(2) move direction

The number of output labels are 32x81.

### Output Labels of Value Neural Network

win or lost

## Learning functions

Learning functions written with Burn is unfinished. The present condition, this software uses ONNX.

### Record format for learning

Record format for learning is as below.

B,119,2726FU,3334FU,7776FU,4344FU, ...

First column is game result. Second Column is game ply. The following columns are moves. When learning Value Neural Network, you use first column. And learning Policy Neural Network, you use columns from third column to last column.

This software use the records created by Gikou-2.0.1.

## Operating environment

(1) OS: Windows 11 Pro

(2) Memory: 16GB or more. About 32GB is recommended.

(3) Memory usage : Sorry, I didn't measured, but the memory usage of this software is not large.

(4) CUDA: 13.4.1

(5) cuDNN: 9.27.0

## How to build

Start console and execute the command below.

cargo build

## How to use

Start console and execute the command below.

cargo run args1 args2 ... args6

## Command-line arguments

You can analyze the specified game record with using this software. The command-line arguments are as follows:

(1) Record file name for analyzing

(2) Game date

(3) Match name

(4) Black Player name

(5) White Player name

(6) Thinking seconds per one move

## Known bugs

Occasionally, a overflow error raises in do move function. I don't find the cause out yet.

## Known problems

(1) You can not direct the number of tasks for Monte Carlo Search.

(2) You can not direct the number of tasks for mate search.

(3) The source code of this software is not refined.

(4) Mate search is not perfect.

## References

I developed this software referring to the softwares as below.

(1) Bonanza

(2) Apery

(3) YaneuraOu

(4) Gikou

(5) dlshogi

As far as I know, the source code for Bonanza and dlshogi is currently not publicly available.

I developed this software referring to the books as below. All books are written in Japanese, so I write the name of the books in Japanese.

(1) 山岡忠夫(2018),『将棋AIで学ぶディープラーニング』マイナビ出版 

(2) 山岡忠夫、加納邦彦(2021), 『強い将棋ソフトの創りかた　Pythonで実装するディープラーニング将棋AI』マイナビ出版

(3) 大槻知史(著)、三宅陽一郎(監修)(2018), 『最強囲碁AI アルファ碁解体新書　増補改訂版』翔泳社

(4) 原田達也(2017), 機械学習プロフェッショナルシリーズ『画像認識』講談社

## About the future

I think I'll add deep CNN functions with using Burn which is the deep learning framework written by Rust.
