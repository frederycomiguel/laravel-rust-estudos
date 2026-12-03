<?php

use App\Models\Member;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Route;

Route::get('/members', fn () => Member::query()->orderByDesc('id')->limit(50)->get());

Route::get('/members/{member}', fn (Member $member) => $member);

Route::post('/members', fn (Request $request) => response()->json(Member::create($request->validate([
    'name' => ['required', 'string', 'max:255'],
    'email' => ['required', 'email', 'max:255'],
]))));
