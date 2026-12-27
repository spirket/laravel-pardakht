<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

// The payments that wait for a verify, and the events that are old enough to
// delete, without a read of the whole table.
return new class extends Migration
{
    public function up(): void
    {
        Schema::table('pardakht_payments', static function (Blueprint $table): void {
            $table->index(['status', 'updated_at']);
            $table->dropIndex(['status']);
        });
        Schema::table('pardakht_events', static function (Blueprint $table): void {
            $table->index('created_at');
        });
    }

    public function down(): void
    {
        Schema::table('pardakht_events', static function (Blueprint $table): void {
            $table->dropIndex(['created_at']);
        });
        Schema::table('pardakht_payments', static function (Blueprint $table): void {
            $table->index('status');
            $table->dropIndex(['status', 'updated_at']);
        });
    }
};
