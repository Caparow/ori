import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {OpenPass, OpenPass_JsonCodec, OpenPass_UEBACodec} from './OpenPass'
import {Wait, Wait_JsonCodec, Wait_UEBACodec} from './Wait'

export class PreviousFlow implements BaboonGeneratedLatest {
    private readonly _address: string | undefined;
    private readonly _state: string;
    private readonly _revision: bigint;
    private readonly _checkpoint: string | undefined;
    private readonly _next: string | undefined;
    private readonly _wait: Wait | undefined;
    private readonly _outcome: string | undefined;
    private readonly _previousState: string | undefined;
    private readonly _openPasses: Array<OpenPass> | undefined;

    constructor(address: string | undefined, state: string, revision: bigint, checkpoint: string | undefined, next: string | undefined, wait: Wait | undefined, outcome: string | undefined, previousState: string | undefined, openPasses: Array<OpenPass> | undefined) {
        this._address = address
        this._state = state
        this._revision = revision
        this._checkpoint = checkpoint
        this._next = next
        this._wait = wait
        this._outcome = outcome
        this._previousState = previousState
        this._openPasses = openPasses
    }

    public get address(): string | undefined {
        return this._address;
    }
    public get state(): string {
        return this._state;
    }
    public get revision(): bigint {
        return this._revision;
    }
    public get checkpoint(): string | undefined {
        return this._checkpoint;
    }
    public get next(): string | undefined {
        return this._next;
    }
    public get wait(): Wait | undefined {
        return this._wait;
    }
    public get outcome(): string | undefined {
        return this._outcome;
    }
    public get previousState(): string | undefined {
        return this._previousState;
    }
    public get openPasses(): Array<OpenPass> | undefined {
        return this._openPasses;
    }

    public toJSON(): Record<string, unknown> {
        return {
            address: this._address !== undefined ? this._address : undefined,
            state: this._state,
            revision: this._revision,
            checkpoint: this._checkpoint !== undefined ? this._checkpoint : undefined,
            next: this._next !== undefined ? this._next : undefined,
            wait: this._wait !== undefined ? this._wait : undefined,
            outcome: this._outcome !== undefined ? this._outcome : undefined,
            previousState: this._previousState !== undefined ? this._previousState : undefined,
            openPasses: this._openPasses !== undefined ? this._openPasses : undefined
        };
    }

    public with(overrides: {address?: string | undefined; state?: string; revision?: bigint; checkpoint?: string | undefined; next?: string | undefined; wait?: Wait | undefined; outcome?: string | undefined; previousState?: string | undefined; openPasses?: Array<OpenPass> | undefined}): PreviousFlow {
        return new PreviousFlow(
            'address' in overrides ? overrides.address! : this._address,
            'state' in overrides ? overrides.state! : this._state,
            'revision' in overrides ? overrides.revision! : this._revision,
            'checkpoint' in overrides ? overrides.checkpoint! : this._checkpoint,
            'next' in overrides ? overrides.next! : this._next,
            'wait' in overrides ? overrides.wait! : this._wait,
            'outcome' in overrides ? overrides.outcome! : this._outcome,
            'previousState' in overrides ? overrides.previousState! : this._previousState,
            'openPasses' in overrides ? overrides.openPasses! : this._openPasses
        );
    }

    public static fromPlain(obj: {address: string | undefined; state: string; revision: bigint; checkpoint: string | undefined; next: string | undefined; wait: Wait | undefined; outcome: string | undefined; previousState: string | undefined; openPasses: Array<OpenPass> | undefined}): PreviousFlow {
        return new PreviousFlow(
            obj.address,
            obj.state,
            obj.revision,
            obj.checkpoint,
            obj.next,
            obj.wait,
            obj.outcome,
            obj.previousState,
            obj.openPasses
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return PreviousFlow.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return PreviousFlow.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#PreviousFlow'
    public baboonTypeIdentifier() {
        return PreviousFlow.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return PreviousFlow.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return PreviousFlow.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return PreviousFlow.BaboonMinReaderVersions
    }
    public static jsonCodec(): PreviousFlow_JsonCodec {
        return PreviousFlow_JsonCodec.instance
    }
    public static binCodec(): PreviousFlow_UEBACodec {
        return PreviousFlow_UEBACodec.instance
    }
}

export class PreviousFlow_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: PreviousFlow): unknown {
        if (this !== PreviousFlow_JsonCodec.lazyInstance.value) {
          return PreviousFlow_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "address": value.address === undefined ? null : value.address,
            "state": value.state,
            "revision": value.revision.toString(),
            "checkpoint": value.checkpoint === undefined ? null : value.checkpoint,
            "next": value.next === undefined ? null : value.next,
            "wait": value.wait === undefined ? null : Wait_JsonCodec.instance.encode(BaboonCodecContext.Default, value.wait),
            "outcome": value.outcome === undefined ? null : value.outcome,
            "previousState": value.previousState === undefined ? null : value.previousState,
            "openPasses": value.openPasses === undefined ? null : Array.from(value.openPasses).map(item => OpenPass_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): PreviousFlow {
        if (this !== PreviousFlow_JsonCodec .lazyInstance.value) {
            return PreviousFlow_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new PreviousFlow (
            obj["address"] === undefined || obj["address"] === null ? undefined : obj["address"] === undefined || obj["address"] === null ? undefined : obj["address"] as string,
            obj["state"] as string,
            BaboonInt64.read(obj["revision"], "i64/u64"),
            obj["checkpoint"] === undefined || obj["checkpoint"] === null ? undefined : obj["checkpoint"] === undefined || obj["checkpoint"] === null ? undefined : obj["checkpoint"] as string,
            obj["next"] === undefined || obj["next"] === null ? undefined : obj["next"] === undefined || obj["next"] === null ? undefined : obj["next"] as string,
            obj["wait"] === undefined || obj["wait"] === null ? undefined : obj["wait"] === undefined || obj["wait"] === null ? undefined : Wait_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["wait"]),
            obj["outcome"] === undefined || obj["outcome"] === null ? undefined : obj["outcome"] === undefined || obj["outcome"] === null ? undefined : obj["outcome"] as string,
            obj["previousState"] === undefined || obj["previousState"] === null ? undefined : obj["previousState"] === undefined || obj["previousState"] === null ? undefined : obj["previousState"] as string,
            obj["openPasses"] === undefined || obj["openPasses"] === null ? undefined : obj["openPasses"] === undefined || obj["openPasses"] === null ? undefined : (obj["openPasses"] as unknown[]).map(item => OpenPass_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return PreviousFlow_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return PreviousFlow_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#PreviousFlow'
    public baboonTypeIdentifier() {
        return PreviousFlow_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new PreviousFlow_JsonCodec())
    public static get instance(): PreviousFlow_JsonCodec {
        return PreviousFlow_JsonCodec.lazyInstance.value
    }
}

export class PreviousFlow_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: PreviousFlow, writer: BaboonBinWriter): void {
        if (this !== PreviousFlow_UEBACodec.lazyInstance.value) {
            PreviousFlow_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.address === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.address);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.state);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.revision);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.checkpoint === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.checkpoint);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.next === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.next);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.wait === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                Wait_UEBACodec.instance.encode(ctx, value.wait, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.outcome === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.outcome);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.previousState === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.previousState);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.openPasses === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.openPasses).length);
                for (const item of value.openPasses) {
                    OpenPass_UEBACodec.instance.encode(ctx, item, buffer);
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            if (value.address === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.address);
            }
            BinTools.writeString(writer, value.state);
            BinTools.writeI64(writer, value.revision);
            if (value.checkpoint === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.checkpoint);
            }
            if (value.next === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.next);
            }
            if (value.wait === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                Wait_UEBACodec.instance.encode(ctx, value.wait, writer);
            }
            if (value.outcome === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.outcome);
            }
            if (value.previousState === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.previousState);
            }
            if (value.openPasses === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.openPasses).length);
                for (const item of value.openPasses) {
                    OpenPass_UEBACodec.instance.encode(ctx, item, writer);
                }
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): PreviousFlow {
        if (this !== PreviousFlow_UEBACodec .lazyInstance.value) {
            return PreviousFlow_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 8);
        if (ctx.useIndices && indexCount !== 8) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const address = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const state = BinTools.readString(reader);
        const revision = BinTools.readI64(reader);
        const checkpoint = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const next = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const wait = (BinTools.readByte(reader) === 0 ? undefined : Wait_UEBACodec.instance.decode(ctx, reader));
        const outcome = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const previousState = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const openPasses = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => OpenPass_UEBACodec.instance.decode(ctx, reader)));
        return new PreviousFlow(
            address,
            state,
            revision,
            checkpoint,
            next,
            wait,
            outcome,
            previousState,
            openPasses,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return PreviousFlow_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return PreviousFlow_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#PreviousFlow'
    public baboonTypeIdentifier() {
        return PreviousFlow_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new PreviousFlow_UEBACodec())
    public static get instance(): PreviousFlow_UEBACodec {
        return PreviousFlow_UEBACodec.lazyInstance.value
    }
}