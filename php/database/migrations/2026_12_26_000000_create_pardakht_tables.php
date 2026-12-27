<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('pardakht_payments', static function (Blueprint $table): void {
            $table->id();
            $table->string('payment_id')->unique();
            $table->string('gateway');
            $table->string('status')->index();
            $table->bigInteger('amount');
            $table->text('data');
            $table->timestamps();
        });
        Schema::create('pardakht_events', static function (Blueprint $table): void {
            $table->id();
            $table->string('payment_id')->index();
            $table->string('gateway');
            $table->string('operation');
            $table->string('status');
            $table->string('refund_id');
            $table->bigInteger('amount');
            $table->string('error_code');
            $table->string('bank_code');
            $table->text('bank_message');
            $table->string('tracking_code');
            $table->bigInteger('duration_ms');
            $table->timestamp('created_at')->nullable();
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('pardakht_events');
        Schema::dropIfExists('pardakht_payments');
    }
};
